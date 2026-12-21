//! Synthesizes a short bell-like "bing" instead of playing a sound file.

use std::{f32::consts::TAU, time::Duration};

const SAMPLE_RATE: usize = 44_100;
const LENGTH: Duration = Duration::from_millis(900);
/// Fundamental pitch (A5) and bell-like partials as (frequency ratio, amplitude, decay per second).
const PITCH: f32 = 880.0;
const PARTIALS: [(f32, f32, f32); 3] = [(1.0, 0.6, 5.0), (2.76, 0.25, 9.0), (5.4, 0.1, 14.0)];
const ATTACK_SECONDS: f32 = 0.004;
const VOLUME: f32 = 0.5;

/// Plays the bing on a background thread so the timer loop never waits for audio.
#[cfg(target_os = "macos")]
pub(crate) fn play() {
    use std::thread;
    use tinyaudio::{OutputDeviceParameters, run_output_device};

    thread::spawn(|| {
        let params = OutputDeviceParameters {
            sample_rate: SAMPLE_RATE,
            channels_count: 1,
            channel_sample_count: SAMPLE_RATE / 20,
        };
        let mut frame = 0usize;
        let device = run_output_device(params, move |data| {
            for sample in data {
                *sample = bing_sample(frame as f32 / SAMPLE_RATE as f32);
                frame += 1;
            }
        });
        match device {
            // The device plays only while it is alive; leave room for the last buffer.
            Ok(_device) => thread::sleep(LENGTH + Duration::from_millis(100)),
            Err(error) => eprintln!("Could not play the alert sound: {error}"),
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn play() {}

fn bing_sample(t: f32) -> f32 {
    if t >= LENGTH.as_secs_f32() {
        return 0.0;
    }
    let attack = (t / ATTACK_SECONDS).min(1.0);
    let tone: f32 = PARTIALS
        .iter()
        .map(|&(ratio, amplitude, decay)| {
            amplitude * (-decay * t).exp() * (TAU * PITCH * ratio * t).sin()
        })
        .sum();
    VOLUME * attack * tone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bing_fades_in_stays_in_range_and_ends_silent() {
        assert_eq!(bing_sample(0.0), 0.0);
        assert_eq!(bing_sample(LENGTH.as_secs_f32()), 0.0);
        let peak = (0..SAMPLE_RATE)
            .map(|frame| bing_sample(frame as f32 / SAMPLE_RATE as f32).abs())
            .fold(0.0, f32::max);
        assert!(peak > 0.1 && peak <= 1.0, "peak {peak}");
    }

    #[test]
    #[ignore = "plays audio"]
    fn plays_the_alert_sound() {
        play();
        std::thread::sleep(LENGTH + Duration::from_millis(300));
    }
}
