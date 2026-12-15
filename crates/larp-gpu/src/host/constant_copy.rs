//! Optional synchronization for HostList's private constant staging buffer.
//! One policy for its whole lifetime, including reuse on a reset list.
use std::mem::ManuallyDrop;
use std::sync::OnceLock;
use windows::Win32::Graphics::Direct3D12::*;

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_SCOPED_BARRIERS").is_ok_and(|s| s.trim() == "1");
        tracing::info!(on, "constant buffer copy barriers (LARP_SCOPED_BARRIERS)");
        on
    })
}

type Scope = (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS);
const COPY: Scope = (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_DEST);

fn reads(compute: bool) -> Scope {
    let sync = if compute {
        D3D12_BARRIER_SYNC_COMPUTE_SHADING
    } else {
        // Direct lists also consume static root descriptors at draw time.
        D3D12_BARRIER_SYNC_DRAW | D3D12_BARRIER_SYNC_ALL_SHADING
    };
    (
        sync,
        D3D12_BARRIER_ACCESS_CONSTANT_BUFFER | D3D12_BARRIER_ACCESS_SHADER_RESOURCE,
    )
}

fn writes(compute: bool) -> Scope {
    let shaders = if compute {
        D3D12_BARRIER_SYNC_COMPUTE_SHADING
    } else {
        D3D12_BARRIER_SYNC_ALL_SHADING
    };
    (
        shaders | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW | D3D12_BARRIER_SYNC_COPY,
        D3D12_BARRIER_ACCESS_UNORDERED_ACCESS | D3D12_BARRIER_ACCESS_COPY_DEST,
    )
}

// D3D12 buffer barriers cover the resource even for a four-byte counter.
fn barrier(buffer: &ID3D12Resource, from: Scope, to: Scope) -> D3D12_BUFFER_BARRIER {
    D3D12_BUFFER_BARRIER {
        SyncBefore: from.0,
        SyncAfter: to.0,
        AccessBefore: from.1,
        AccessAfter: to.1,
        // SAFETY: borrowed for the synchronous Barrier call, never released by the record.
        pResource: ManuallyDrop::new(Some(unsafe { std::ptr::read(buffer) })),
        Offset: 0,
        Size: u64::MAX,
    }
}

fn emit(list: &ID3D12GraphicsCommandList7, barriers: &[D3D12_BUFFER_BARRIER]) {
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_BUFFER,
        NumBarriers: barriers.len() as u32,
        Anonymous: D3D12_BARRIER_GROUP_0 {
            pBufferBarriers: barriers.as_ptr(),
        },
    };
    // SAFETY: the barrier records and their resources outlive this call.
    unsafe { list.Barrier(&[group]) };
}

pub(super) fn before(
    list: &ID3D12GraphicsCommandList7,
    compute: bool,
    source: &ID3D12Resource,
    scratch: &ID3D12Resource,
    reused: bool,
    unique: bool,
) {
    if unique {
        let src = barrier(
            source,
            writes(compute),
            (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_SOURCE),
        );
        if reused {
            emit(list, &[src, barrier(scratch, reads(compute), COPY)]);
        } else {
            emit(list, &[src]);
        }
    } else {
        if reused {
            emit(list, &[barrier(scratch, reads(compute), COPY)]);
        }
        // SAFETY: same global ordering as the default path for aliased sources.
        unsafe {
            list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                ..Default::default()
            }]);
        }
    }
}

pub(super) fn after(list: &ID3D12GraphicsCommandList7, compute: bool, scratch: &ID3D12Resource) {
    emit(list, &[barrier(scratch, COPY, reads(compute))]);
}

#[test]
fn copy_scopes_cover_counters_and_both_consumers() {
    for compute in [true, false] {
        let (sync, access) = writes(compute);
        assert!(
            sync.contains(D3D12_BARRIER_SYNC_COPY | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW)
        );
        assert!(
            access.contains(D3D12_BARRIER_ACCESS_COPY_DEST | D3D12_BARRIER_ACCESS_UNORDERED_ACCESS)
        );
        let (sync, access) = reads(compute);
        assert_eq!(sync.contains(D3D12_BARRIER_SYNC_DRAW), !compute);
        assert!(
            access.contains(
                D3D12_BARRIER_ACCESS_CONSTANT_BUFFER | D3D12_BARRIER_ACCESS_SHADER_RESOURCE
            )
        );
    }
}

#[test]
#[ignore = "requires a D3D12 device with enhanced barriers, run in isolation"]
fn counter_copies_on_direct_and_compute() -> windows::core::Result<()> {
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
    use windows::core::Interface;

    // SAFETY: fresh device, all command resources retained until fence completion.
    unsafe {
        let mut debug: Option<ID3D12Debug> = None;
        match D3D12GetDebugInterface(&mut debug) {
            Ok(()) => debug.unwrap().EnableDebugLayer(),
            Err(err) => eprintln!("D3D12 debug layer unavailable: {err}"),
        }
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device)?;
        let device = device.unwrap();
        let factory: windows::Win32::Graphics::Dxgi::IDXGIFactory4 =
            windows::Win32::Graphics::Dxgi::CreateDXGIFactory1()?;
        let adapter: windows::Win32::Graphics::Dxgi::IDXGIAdapter1 =
            factory.EnumAdapterByLuid(device.GetAdapterLuid())?;
        let desc = adapter.GetDesc1()?;
        eprintln!("D3D12 adapter: {:04x}:{:04x}", desc.VendorId, desc.DeviceId);
        let messages = device.cast::<ID3D12InfoQueue>().ok();
        eprintln!("D3D12 debug layer active: {}", messages.is_some());
        let buffer = |heap, flags, state| -> windows::core::Result<ID3D12Resource> {
            let mut out = None;
            device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: heap,
                    ..Default::default()
                },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: 1024,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                },
                state,
                None,
                &mut out,
            )?;
            Ok(out.unwrap())
        };
        for kind in [
            D3D12_COMMAND_LIST_TYPE_DIRECT,
            D3D12_COMMAND_LIST_TYPE_COMPUTE,
        ] {
            let compute = kind == D3D12_COMMAND_LIST_TYPE_COMPUTE;
            let queue: ID3D12CommandQueue =
                device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Type: kind,
                    ..Default::default()
                })?;
            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(kind)?;
            let list: ID3D12GraphicsCommandList7 =
                device.CreateCommandList(0, kind, &alloc, None)?;
            let local = || {
                buffer(
                    D3D12_HEAP_TYPE_DEFAULT,
                    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                    D3D12_RESOURCE_STATE_COMMON,
                )
            };
            let src = local()?;
            let scratch = local()?;
            let upload = buffer(
                D3D12_HEAP_TYPE_UPLOAD,
                D3D12_RESOURCE_FLAG_NONE,
                D3D12_RESOURCE_STATE_GENERIC_READ,
            )?;
            let result = buffer(
                D3D12_HEAP_TYPE_READBACK,
                D3D12_RESOURCE_FLAG_NONE,
                D3D12_RESOURCE_STATE_COPY_DEST,
            )?;
            let expected = [0xfedcba98u32, 42, 0x12345678];
            let mut p = std::ptr::null_mut();
            upload.Map(0, None, Some(&mut p))?;
            p.cast::<[u32; 3]>().write(expected);
            upload.Unmap(0, None);
            list.CopyBufferRegion(&src, 0, &upload, 0, 12);
            for i in 0..3 {
                before(&list, compute, &src, &scratch, i != 0, i != 2);
                list.CopyBufferRegion(&scratch, i * 256, &src, i * 4, 4);
                after(&list, compute, &scratch);
            }
            emit(
                &list,
                &[barrier(
                    &scratch,
                    reads(compute),
                    (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_SOURCE),
                )],
            );
            for i in 0..3 {
                list.CopyBufferRegion(&result, i * 4, &scratch, i * 256, 4);
            }
            list.Close()?;
            queue.ExecuteCommandLists(&[Some(list.cast()?)]);
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            queue.Signal(&fence, 1)?;
            let start = std::time::Instant::now();
            while fence.GetCompletedValue() < 1 {
                assert!(start.elapsed().as_secs() < 10, "copy timed out");
                std::thread::yield_now();
            }
            device.GetDeviceRemovedReason()?;
            result.Map(0, None, Some(&mut p))?;
            let read = p.cast::<[u32; 3]>().read();
            result.Unmap(0, None);
            assert_eq!(read, expected);
            if let Some(q) = &messages {
                for i in 0..q.GetNumStoredMessages() {
                    let mut n = 0;
                    q.GetMessage(i, None, &mut n)?;
                    let mut bytes = vec![0u64; n.div_ceil(8)];
                    let msg = bytes.as_mut_ptr().cast::<D3D12_MESSAGE>();
                    q.GetMessage(i, Some(msg), &mut n)?;
                    if (*msg).Severity.0 <= D3D12_MESSAGE_SEVERITY_WARNING.0 {
                        let text = std::slice::from_raw_parts(
                            (*msg).pDescription,
                            (*msg).DescriptionByteLength,
                        );
                        panic!("{}", String::from_utf8_lossy(text));
                    }
                }
            }
        }
    }
    Ok(())
}
