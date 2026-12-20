//! Bypass the copy-span planner when uploads are already disjoint.

use super::{CopySpan, copy_spans};

#[derive(Clone, Copy)]
pub(super) struct Upload {
    pub(super) to: usize,
    pub(super) from: usize,
    pub(super) at: u64,
    pub(super) offset: u64,
    pub(super) len: u64,
    pub(super) class: usize,
}

pub(super) enum Plan {
    Direct(usize),
    Spans(Vec<CopySpan>),
}

impl Drop for Plan {
    fn drop(&mut self) {
        if let Self::Spans(spans) = self
            && spans.capacity() <= super::COPY_SCRATCH_LIMIT
        {
            spans.clear();
            super::COPY_SCRATCH.with_borrow_mut(|scratch| {
                if spans.capacity() > scratch.spans.capacity() {
                    scratch.spans = std::mem::take(spans);
                }
            });
        }
    }
}

/// The common case is grouped by destination, with increasing offsets.
fn linear(n: usize, upload: &impl Fn(usize) -> Upload) -> bool {
    let mut previous = None;
    for index in 0..n {
        let c = upload(index);
        let Some(end) = c.at.checked_add(c.len) else { return false };
        if c.len == 0 || previous.is_some_and(|(to, end)| c.to < to || (c.to == to && c.at < end)) {
            return false;
        }
        previous = Some((c.to, end));
    }
    true
}

/// Also accept interleaved uploads when each destination is ordered on its
/// own. Keep the number of comparisons per upload bounded.
fn interleaved(n: usize, upload: &impl Fn(usize) -> Upload) -> bool {
    let mut ends = [(0usize, 0u64); 8];
    let mut used = 0;
    for index in 0..n {
        let c = upload(index);
        let Some(end) = c.at.checked_add(c.len) else { return false };
        if c.len == 0 {
            return false;
        }
        if let Some((_, last)) = ends[..used].iter_mut().find(|(to, _)| *to == c.to) {
            if c.at < *last {
                return false;
            }
            *last = end;
        } else {
            if used == ends.len() {
                return false;
            }
            ends[used] = (c.to, end);
            used += 1;
        }
    }
    true
}

pub(super) fn prepare(n: usize, upload: impl Fn(usize) -> Upload) -> Plan {
    if linear(n, &upload) || (n >= 16 && interleaved(n, &upload)) {
        Plan::Direct(n)
    } else {
        Plan::Spans(copy_spans((0..n).map(|i| {
            let c = upload(i);
            (c.to, c.at, c.len)
        })))
    }
}

impl Plan {
    pub(super) fn is_empty(&self) -> bool {
        match self {
            Self::Direct(n) => *n == 0,
            Self::Spans(spans) => spans.is_empty(),
        }
    }

    /// Emit (upload index, destination offset, source offset, length).
    pub(super) fn emit(
        &self,
        upload: impl Fn(usize) -> Upload,
        copy: impl FnMut(usize, u64, u64, u64),
    ) {
        match self {
            Self::Direct(n) => emit(
                (0..*n).map(|i| (i, upload(i))),
                copy,
            ),
            Self::Spans(spans) => emit(
                spans.iter().map(|span| {
                    let mut c = upload(span.copy);
                    c.offset += span.from - c.at;
                    c.at = span.from;
                    c.len = span.to - span.from;
                    (span.copy, c)
                }),
                copy,
            ),
        }
    }
}

fn emit(
    mut uploads: impl Iterator<Item = (usize, Upload)>,
    mut copy: impl FnMut(usize, u64, u64, u64),
) {
    let Some((mut first, mut current)) = uploads.next() else { return };
    for (index, next) in uploads {
        if (current.to, current.from, current.class) == (next.to, next.from, next.class)
            && current.at.checked_add(current.len) == Some(next.at)
            && current.offset.checked_add(current.len) == Some(next.offset)
            && let Some(length) = current.len.checked_add(next.len)
        {
            current.len = length;
        } else {
            copy(first, current.at, current.offset, current.len);
            first = index;
            current = next;
        }
    }
    copy(first, current.at, current.offset, current.len);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_disjoint_destinations_reuse_scratch_without_heap_work() {
        use super::super::{COPY_SCRATCH, COPY_SCRATCH_LIMIT, CopyScratch};
        COPY_SCRATCH.set(CopyScratch::default());
        let info = |i: usize| Upload {
            to: i % 3, from: i, at: ((63 - i) * 4) as u64, offset: 0, len: 4, class: 0,
        };
        let run = || {
            let plan = prepare(64, info);
            assert!(matches!(plan, Plan::Spans(_)));
            let mut count = 0;
            let mut last = None;
            plan.emit(info, |i, at, offset, len| {
                let c = info(i);
                assert!(last.is_none_or(|key| key < (c.to, at)));
                assert_eq!((at, offset, len), (c.at, 0, 4));
                last = Some((c.to, at));
                count += 1;
            });
            assert_eq!(count, 64);
            drop(plan);
            COPY_SCRATCH.with_borrow(|scratch| {
                assert!(scratch.starts.is_empty() && scratch.spans.is_empty());
                assert!(scratch.starts.capacity() >= 64 && scratch.spans.capacity() >= 64);
                assert_eq!(scratch.active.capacity(), 0);
                (scratch.starts.as_ptr(), scratch.spans.as_ptr())
            })
        };
        assert_eq!(run(), run());
        // A plan held across another preparation keeps exclusive ownership.
        let outer = prepare(64, info);
        run();
        let mut count = 0;
        outer.emit(info, |_, _, _, _| count += 1);
        assert_eq!(count, 64);
        drop(outer);
        drop(prepare(COPY_SCRATCH_LIMIT + 1, |i| Upload {
            to: 0, from: i, at: 0, offset: 0, len: 1, class: 0,
        }));
        COPY_SCRATCH.with_borrow(|s| {
            assert!(s.starts.capacity() <= COPY_SCRATCH_LIMIT);
            assert!(s.active.capacity() <= COPY_SCRATCH_LIMIT);
            assert!(s.spans.capacity() <= COPY_SCRATCH_LIMIT);
        });
    }

    #[test]
    fn mixed_plans_match_sequential_writes_byte_for_byte() {
        let mut seed = 0x576a_113d_u32;
        let mut next = |limit: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) % limit
        };
        for n in (0..96).cycle().take(1024) {
            let mut expected = [[None; 96]; 10];
            let mut uploads = Vec::new();
            for _ in 0..n {
                let c = Upload {
                    to: next(10) as usize, from: next(4) as usize, at: u64::from(next(80)),
                    offset: u64::from(next(128)), len: u64::from(next(17)), class: next(4) as usize,
                };
                for j in 0..c.len {
                    expected[c.to][(c.at + j) as usize] = Some((c.from, c.offset + j, c.class));
                }
                uploads.push(c);
            }
            let info = |i: usize| {
                let c = &uploads[i];
                Upload { to: c.to, from: c.from, at: c.at, offset: c.offset, len: c.len, class: c.class }
            };
            let plan = prepare(n, info);
            let mut actual = [[None; 96]; 10];
            plan.emit(info, |i, at, offset, len| {
                let c = info(i);
                assert_ne!(len, 0);
                for j in 0..len {
                    let slot = &mut actual[c.to][(at + j) as usize];
                    assert!(slot.replace((c.from, offset + j, c.class)).is_none());
                }
            });
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn direct_uploads_fold_only_matching_adjacent_ranges() {
        let info = |index| Upload {
            to: 0,
            from: 1,
            at: (index * 4) as u64,
            offset: (index * 4) as u64,
            len: 4,
            class: usize::from(index == 2),
        };
        let plan = prepare(3, info);
        assert!(matches!(plan, Plan::Direct(3)));
        let mut sent = Vec::new();
        plan.emit(info, |index, at, offset, len| sent.push((index, at, offset, len)));
        assert_eq!(sent, [(0, 0, 0, 8), (2, 8, 8, 4)]);
    }

    #[test]
    fn interleaved_uploads_need_disjoint_preordered_destinations() {
        let info = |index: usize| Upload {
            to: index % 2,
            from: 2,
            at: (index / 2 * 4) as u64,
            offset: (index * 4) as u64,
            len: 4,
            class: 0,
        };
        assert!(matches!(prepare(16, info), Plan::Direct(16)));
        let overlapping = |index| {
            let mut c = info(index);
            if index == 14 {
                c.at -= 2;
            }
            c
        };
        let plan = prepare(16, overlapping);
        assert!(matches!(plan, Plan::Spans(_)));
        let mut sent = Vec::new();
        plan.emit(overlapping, |index, at, offset, len| {
            if index == 12 || index == 14 {
                sent.push((index, at, offset, len));
            }
        });
        assert_eq!(sent, [(12, 24, 48, 2), (14, 26, 56, 4)]);
    }
}
