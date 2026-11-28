//! Diagnostics: every resource barrier the layer records, counted by the line that
//! records it and by its kind (`VICTORY_BARRIER_CENSUS=1`, said every 10 s per frame).
//! Each barrier between two of the title's small passes makes the card drain; this says
//! which of ours are there and what they move.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Graphics::Direct3D12::*;

static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

fn on() -> bool {
    *ON.get_or_init(|| std::env::var_os("VICTORY_BARRIER_CENSUS").is_some_and(|v| v == "1"))
}

/// (file, line, kind, before, after) -> barriers.
type Key = (&'static str, u32, i32, i32, i32);
static COUNTS: Mutex<Option<HashMap<Key, u64>>> = Mutex::new(None);
static CALLS: Mutex<Option<HashMap<(&'static str, u32), u64>>> = Mutex::new(None);
static SAYING: AtomicBool = AtomicBool::new(false);
static SINCE: Mutex<Option<(std::time::Instant, u64)>> = Mutex::new(None);

/// `list.ResourceBarrier(barriers)`, counted.
///
/// # Safety
/// As `ID3D12GraphicsCommandList::ResourceBarrier`: an open list and valid barriers.
#[track_caller]
pub(crate) unsafe fn rb(list: &ID3D12GraphicsCommandList, barriers: &[D3D12_RESOURCE_BARRIER]) {
    if on() {
        record(std::panic::Location::caller(), barriers);
    }
    // SAFETY: the caller's.
    unsafe { list.ResourceBarrier(barriers) }
}

fn record(at: &'static std::panic::Location<'static>, barriers: &[D3D12_RESOURCE_BARRIER]) {
    {
        let mut calls = CALLS.lock().unwrap_or_else(|e| e.into_inner());
        *calls.get_or_insert_default().entry((at.file(), at.line())).or_insert(0) += 1;
        let mut counts = COUNTS.lock().unwrap_or_else(|e| e.into_inner());
        let counts = counts.get_or_insert_default();
        for b in barriers {
            let (before, after) = if b.Type == D3D12_RESOURCE_BARRIER_TYPE_TRANSITION {
                // SAFETY: a transition barrier's union member.
                let t = unsafe { &b.Anonymous.Transition };
                (t.StateBefore.0, t.StateAfter.0)
            } else {
                (-1, -1)
            };
            *counts.entry((at.file(), at.line(), b.Type.0, before, after)).or_insert(0) += 1;
        }
    }
    let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
    let (began, frame0) = *since.get_or_insert((std::time::Instant::now(), crate::frame::current()));
    if began.elapsed() < std::time::Duration::from_secs(10) || SAYING.swap(true, Ordering::Relaxed) {
        return;
    }
    let frames = (crate::frame::current().saturating_sub(frame0)).max(1) as f64;
    *since = Some((std::time::Instant::now(), crate::frame::current()));
    drop(since);
    let counts = COUNTS.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
    let calls = CALLS.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
    let total: u64 = counts.values().sum();
    let ncalls: u64 = calls.values().sum();
    let mut by_line: HashMap<(&str, u32), (u64, Vec<(i32, i32, i32, u64)>)> = HashMap::new();
    for ((f, l, k, b, a), n) in counts {
        let e = by_line.entry((f, l)).or_default();
        e.0 += n;
        e.1.push((k, b, a, n));
    }
    let mut lines: Vec<_> = by_line.into_iter().collect();
    lines.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    let text: Vec<String> = lines
        .iter()
        .take(20)
        .map(|((f, l), (n, kinds))| {
            let mut kinds = kinds.clone();
            kinds.sort_by_key(|k| std::cmp::Reverse(k.3));
            let what: Vec<String> = kinds
                .iter()
                .take(3)
                .map(|(k, b, a, n)| match k {
                    0 => format!("{:.1} {b:#x}->{a:#x}", *n as f64 / frames),
                    1 => format!("{:.1} aliasing", *n as f64 / frames),
                    _ => format!("{:.1} uav", *n as f64 / frames),
                })
                .collect();
            let file = f.rsplit(['\\', '/']).next().unwrap_or(f);
            format!("{:.1} at {file}:{l} in {:.1} calls [{}]", *n as f64 / frames, *calls.get(&(*f, *l)).unwrap_or(&0) as f64 / frames, what.join(", "))
        })
        .collect();
    tracing::info!(
        "barriers per frame (VICTORY_BARRIER_CENSUS): {:.0} in {:.0} calls; by line: {}",
        total as f64 / frames,
        ncalls as f64 / frames,
        text.join("; ")
    );
    SAYING.store(false, Ordering::Relaxed);
}

/// `device.CreateComputePipelineState(desc)`, the pipeline named after the line that made it
/// (`victory <file>:<line>`), so that a GPU trace tells the layer's own passes apart.
///
/// # Safety
/// As `ID3D12Device::CreateComputePipelineState`.
#[track_caller]
pub(crate) unsafe fn ccps<T: windows::core::Interface>(
    device: &ID3D12Device,
    desc: *const D3D12_COMPUTE_PIPELINE_STATE_DESC,
) -> windows::core::Result<T> {
    let at = std::panic::Location::caller();
    // SAFETY: the caller's.
    let made: windows::core::Result<T> = unsafe { device.CreateComputePipelineState(desc) };
    if let Ok(p) = &made
        && let Ok(object) = p.cast::<ID3D12Object>()
    {
        let file = at.file().rsplit(['\\', '/']).next().unwrap_or(at.file());
        // SAFETY: a plain call on a live object.
        let _ = unsafe { object.SetName(&windows::core::HSTRING::from(format!("victory {file}:{}", at.line()))) };
    }
    made
}
