use std::f32::consts::TAU;

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(psz_sound: *const u8, hmod: usize, fdw_sound: u32) -> i32;
}

/// Synthesizes the 3.8s VEIL RUST intro soundscape (air sweeps + warm harmonic pads)
/// into an in-memory 44.1kHz 16-bit mono WAV and plays it asynchronously via Win32 PlaySoundW.
/// Zero external audio crates or non-system DLLs required!
pub fn play_intro_sfx() {
    #[cfg(target_os = "windows")]
    std::thread::spawn(|| {
        const SR: usize = 22050; // 22.05 kHz keeps buffer tiny (~168 KB) and warm
        const DUR_S: f32 = 3.8;
        let n_samples = (SR as f32 * DUR_S) as usize;
        let mut mix = vec![0.0f32; n_samples];

        fn add_pad(mix: &mut [f32], sr: usize, t_start: f32, freq: f32, dur: f32, vol: f32, attack: f32) {
            let n_samples = mix.len();
            let i0 = (t_start * sr as f32) as usize;
            let len = (dur * sr as f32) as usize;
            let att_samples = (attack * sr as f32).max(1.0);
            for k in 0..len {
                let idx = i0 + k;
                if idx >= n_samples {
                    break;
                }
                let t = k as f32 / sr as f32;
                let env = if (k as f32) < att_samples {
                    (k as f32 / att_samples) * vol
                } else {
                    let rem = 1.0 - ((k as f32 - att_samples) / (len as f32 - att_samples).max(1.0));
                    vol * rem.max(0.0).powf(2.2)
                };
                mix[idx] += (TAU * freq * t).sin() * env;
            }
        }

        fn add_air(mix: &mut [f32], sr: usize, seed: &mut u32, t_start: f32, dur: f32, f0: f32, f1: f32, vol: f32) {
            let n_samples = mix.len();
            let i0 = (t_start * sr as f32) as usize;
            let len = (dur * sr as f32) as usize;
            let mut lp = 0.0f32;
            for k in 0..len {
                let idx = i0 + k;
                if idx >= n_samples {
                    break;
                }
                *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let white = ((*seed >> 16) as f32 / 32768.0) - 1.0;
                let u = k as f32 / len.max(1) as f32;
                let cutoff = f0 * (f1 / f0).powf(u);
                let alpha = (TAU * cutoff / sr as f32).clamp(0.01, 0.85);
                lp += alpha * (white - lp);
                let tri = if u < 0.5 { u * 2.0 } else { (1.0 - u) * 2.0 };
                mix[idx] += lp * vol * tri.powf(1.5);
            }
        }

        let mut seed: u32 = 0x9E37_79B9;

        // 0.10s: appear()
        add_air(&mut mix, SR, &mut seed, 0.10, 0.90, 200.0, 1600.0, 0.14);
        add_pad(&mut mix, SR, 0.10, 110.0, 1.40, 0.20, 0.45);

        // 1.00s: glow()
        add_pad(&mut mix, SR, 1.00, 110.0, 1.30, 0.26, 0.05);
        add_pad(&mut mix, SR, 1.00, 220.0, 1.30, 0.12, 0.05);
        add_pad(&mut mix, SR, 1.00, 330.0, 1.30, 0.08, 0.08);
        add_pad(&mut mix, SR, 1.00, 880.0, 1.00, 0.04, 0.10);

        // 1.50s: text()
        add_air(&mut mix, SR, &mut seed, 1.50, 0.80, 1600.0, 250.0, 0.15);
        add_pad(&mut mix, SR, 1.70, 165.0, 0.90, 0.12, 0.20);

        // 2.80s: sub()
        add_pad(&mut mix, SR, 2.80, 880.0, 0.90, 0.05, 0.02);
        add_pad(&mut mix, SR, 2.90, 1320.0, 0.85, 0.03, 0.02);

        // Encode 16-bit PCM WAV in memory
        let data_bytes = (n_samples * 2) as u32;
        let mut wav = Vec::with_capacity(44 + data_bytes as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&(SR as u32).to_le_bytes());
        wav.extend_from_slice(&((SR * 2) as u32).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_bytes.to_le_bytes());

        for s in mix {
            let clamped = (s * 0.85).clamp(-1.0, 1.0);
            let pcm = (clamped * 32767.0) as i16;
            wav.extend_from_slice(&pcm.to_le_bytes());
        }

        // Keep buffer alive for duration of playback using SND_SYNC on this background thread
        const SND_SYNC: u32 = 0x0000;
        const SND_NODEFAULT: u32 = 0x0002;
        const SND_MEMORY: u32 = 0x0004;
        unsafe {
            let _ = PlaySoundW(wav.as_ptr(), 0, SND_MEMORY | SND_SYNC | SND_NODEFAULT);
        }
    });
}
