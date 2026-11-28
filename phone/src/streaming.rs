//! Live codec scheduling. Keep enough frames for a bounded CPU slice, without
//! accumulating a full packet of avoidable delay at the firmware input.
pub const PACKET_FRAMES: usize = 128;
pub const INPUT_READY: usize = 64;
pub const GUARD_FRAMES: usize = 16;
pub const PREBUFFER_SECONDS: f64 = 0.006;
const MAX_PREBUFFER_SECONDS: f64 = 0.024;
pub const MAX_PLAYBACK_SECONDS: f64 = 0.04;
pub const BOOT_NS: u64 = 1_000_000_000;

pub fn prebuffer_frames(rate: f64) -> usize {
    (rate * PREBUFFER_SECONDS).ceil() as usize
}

pub fn recovery_prebuffer_frames(current: usize, rate: f64) -> usize {
    // An underrun means this worker/audio-thread pair needs more scheduling
    // slack. Increase the refill target by two quanta, without changing PCM.
    (current + 2 * PACKET_FRAMES).min((rate * MAX_PREBUFFER_SECONDS).ceil() as usize)
}

pub fn slice_ns(pending: usize, rate: f64) -> u64 {
    if pending < INPUT_READY || rate <= 0. || !rate.is_finite() {
        return 0;
    }
    (((pending - GUARD_FRAMES) as f64 * 1e9 / rate).min(2_000_000.)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_increases_headroom_up_to_the_playback_reserve_limit() {
        for rate in [44_100., 48_000., 96_000.] {
            let initial = prebuffer_frames(rate);
            let first = recovery_prebuffer_frames(initial, rate);
            assert_eq!(first, initial + 256);
            let max = (rate * MAX_PREBUFFER_SECONDS).ceil() as usize;
            let after_many = (0..20).fold(initial, |current, _| {
                recovery_prebuffer_frames(current, rate)
            });
            assert_eq!(after_many, max);
            assert!(max < (rate * MAX_PLAYBACK_SECONDS) as usize);
        }
    }
}
