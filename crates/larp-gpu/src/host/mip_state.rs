//! Legacy states for texture-to-texture copies in the graphics mip list.
use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATES,
};

/// A mip handle normally rests in shader-read | COPY_SOURCE. Keep that
/// read mask intact, including when transitioning out of COPY_DEST. The
/// wave planner still detects read/write conflicts using the original
/// access kinds. Other textures still require the explicit copy state.
#[inline]
pub(crate) fn source(rest: D3D12_RESOURCE_STATES) -> D3D12_RESOURCE_STATES {
    if rest.contains(D3D12_RESOURCE_STATE_COPY_SOURCE) {
        rest
    } else {
        D3D12_RESOURCE_STATE_COPY_SOURCE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D12::*;

    const SRC: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_SOURCE;
    const DST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_DEST;

    #[test]
    fn only_resting_states_with_copy_access_can_be_reused() {
        let shader = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
            | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        assert_eq!(source(shader | SRC), shader | SRC);
        assert_eq!(source(shader), SRC);
        assert_eq!(source(D3D12_RESOURCE_STATE_COMMON), SRC);
        assert_eq!(source(DST), SRC);
    }

    #[test]
    fn every_write_boundary_survives_and_final_state_matches() {
        let rest = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE | SRC;
        // Enumerate short sequences, including sources written earlier in
        // this list and destinations which were readable in a prior list.
        for initial in [rest, DST] {
            for mask in 0u32..256 {
                let mut old = initial;
                let mut new = initial;
                let mut old_count = 0;
                let mut new_count = 0;
                for i in 0..=8 {
                    let (before, after) = if i == 8 {
                        (rest, rest)
                    } else if mask & (1 << i) == 0 {
                        (SRC, source(rest))
                    } else {
                        (DST, DST)
                    };
                    assert_eq!(old == DST, new == DST);
                    assert_eq!(before == DST, after == DST);
                    old_count += usize::from(old != before);
                    new_count += usize::from(new != after);
                    (old, new) = (before, after);
                }
                assert_eq!(old, new);
                assert!(new_count <= old_count);
                if mask == 0 && initial == rest {
                    assert_eq!((old_count, new_count), (2, 0));
                }
            }
        }
    }
}
