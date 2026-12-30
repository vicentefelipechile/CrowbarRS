// Tiny procedural UI sound effects for the CrowbarRS GUI.
//
// Sounds are synthesized on the fly into short 16-bit mono WAV files and
// played asynchronously through whatever audio player is available on the
// machine (PulseAudio, PipeWire, ALSA, ffplay, afplay or winmm). Nothing here
// blocks the UI thread and all failures are silently ignored.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    /// Short soft tick when selecting navigation items, toggles or options.
    Select,
    /// Crisp two-tone chime when a task finishes successfully.
    Done,
    /// Low double buzz when a task fails.
    Error,
}

/// Enable or disable UI sounds (the user preference lives in Settings).
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Fire-and-forget playback on a detached worker thread.
pub fn play(sfx: Sfx) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if std::env::var_os("CROWBARRS_NO_SOUND").is_some() {
        return;
    }
    std::thread::spawn(move || {
        let _ = play_blocking(sfx);
    });
}

fn play_blocking(sfx: Sfx) -> Option<()> {
    let path = wav_path(sfx)?;
    play_file(&path);
    Some(())
}

fn wav_path(sfx: Sfx) -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("crowbars_sfx");
    let _ = std::fs::create_dir_all(&dir);
    let (name, samples) = match sfx {
        Sfx::Select => ("select", synth_select()),
        Sfx::Done => ("done", synth_done()),
        Sfx::Error => ("error", synth_error()),
    };
    let path = dir.join(format!("{}.wav", name));
    if !path.is_file() {
        let bytes = encode_wav(&samples, 44_100);
        std::fs::write(&path, bytes).ok()?;
    }
    Some(path)
}

fn encode_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

const SR: f32 = 44_100.0;

fn silence(ms: f32) -> Vec<f32> {
    vec![0.0; (ms / 1000.0 * SR) as usize]
}

/// Soft mechanical tick: a quick high sine with a tiny noise transient.
fn synth_select() -> Vec<f32> {
    let dur = 0.075_f32;
    let n = (dur * SR) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = 0x1234_5678u32;
    for i in 0..n {
        let t = i as f32 / SR;
        let p = t / dur;
        let freq = 1180.0 - 420.0 * p;
        let env = (-9.0 * t).exp() * (1.0 - p).max(0.0).powf(0.6);
        let main = (std::f32::consts::TAU * freq * t).sin();
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        let noise = (rng as f32 / u32::MAX as f32 - 0.5) * (-70.0 * t).exp();
        out.push((main * 0.16 + noise * 0.06) * env);
    }
    out
}

fn note(out: &mut Vec<f32>, start_ms: f32, freq: f32, ms: f32, amp: f32, bell: bool) {
    let start = (start_ms / 1000.0 * SR) as usize;
    let n = (ms / 1000.0 * SR) as usize;
    if out.len() < start + n {
        out.resize(start + n, 0.0);
    }
    for i in 0..n {
        let t = i as f32 / SR;
        let p = t / (ms / 1000.0);
        let attack = (t / 0.006).min(1.0);
        let env = attack * (-(3.8 + if bell { 1.5 } else { 0.0 }) * p).exp() * (1.0 - p).max(0.0);
        let w = std::f32::consts::TAU * freq * t;
        let s = if bell {
            w.sin() * 0.72 + (w * 2.0).sin() * 0.18 + (w * 3.0).sin() * 0.08
        } else {
            w.sin() * 0.8 + (w * 2.0).sin() * 0.12
        };
        out[start + i] += s * env * amp;
    }
}

/// Rising E5 -> B5 -> E6 bell arpeggio for a finished task.
fn synth_done() -> Vec<f32> {
    let mut out = Vec::new();
    note(&mut out, 0.0, 659.25, 190.0, 0.12, true);
    note(&mut out, 70.0, 987.77, 200.0, 0.11, true);
    note(&mut out, 140.0, 1318.51, 260.0, 0.13, true);
    out.extend(silence(30.0));
    out
}

/// Low descending double tone for errors.
fn synth_error() -> Vec<f32> {
    let mut out = Vec::new();
    note(&mut out, 0.0, 233.08, 130.0, 0.16, false);
    note(&mut out, 120.0, 174.61, 200.0, 0.17, false);
    out.extend(silence(20.0));
    out
}

fn play_file(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        if play_windows(path) {
            return;
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = run_player("afplay", &[path.as_os_str()]);
        return;
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let p = path.to_string_lossy().into_owned();
        let candidates: [(&str, Vec<&str>); 4] = [
            ("paplay", vec![p.as_str()]),
            ("pw-play", vec![p.as_str()]),
            ("aplay", vec!["-q", p.as_str()]),
            (
                "ffplay",
                vec!["-nodisp", "-autoexit", "-loglevel", "quiet", p.as_str()],
            ),
        ];
        for (prog, args) in candidates {
            if run_player(prog, &args) {
                return;
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn run_player(prog: &str, args: &[&str]) -> bool {
    let spawned = Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        Ok(mut child) => child.wait().map(|s| s.success()).unwrap_or(false),
        Err(_) => false,
    }
}

#[cfg(target_os = "windows")]
fn play_windows(path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(psz_sound: *const u16, hmod: *mut core::ffi::c_void, fdw_sound: u32) -> i32;
    }
    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_FILENAME: u32 = 0x0002_0000;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let ok = unsafe {
        PlaySoundW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            SND_ASYNC | SND_NODEFAULT | SND_FILENAME,
        ) != 0
    };
    if ok {
        std::thread::sleep(std::time::Duration::from_millis(280));
    }
    ok
}
