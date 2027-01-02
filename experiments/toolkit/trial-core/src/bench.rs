//! Timing of a continuous slider movement, taken the same way in the three programs.
//!
//! The program calls [`Bench::frame`] once at the start of every frame it draws, and moves the exposure slider to the
//! returned value through the path a user's drag takes. Time between frames includes waiting for the display, so it
//! shows fluidity (CTL-1, PRE-2); processor time without the picture's own computation shows what the toolkit costs.

use std::time::{Duration, Instant};

/// Frames left out of the figures: windows, fonts and shaders are still being set up.
const WARM_UP: usize = 30;

/// A running measurement.
pub struct Bench {
    frames: usize,
    seen: usize,
    last: Option<Instant>,
    intervals: Vec<Duration>,
    compute: Vec<Duration>,
    compute_cpu: Duration,
    cpu_at_start: Duration,
    first_frame: Option<Duration>,
}

/// What to do in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Move the exposure slider here and ask for another frame.
    Exposure(f64),
    /// Print the report and quit.
    Done,
}

impl Bench {
    pub fn new(frames: usize) -> Bench {
        Bench {
            frames,
            seen: 0,
            last: None,
            intervals: Vec::with_capacity(frames),
            compute: Vec::with_capacity(frames),
            compute_cpu: Duration::ZERO,
            cpu_at_start: Duration::ZERO,
            first_frame: None,
        }
    }

    pub fn frame(&mut self) -> Step {
        let now = Instant::now();
        self.first_frame.get_or_insert_with(process_age);
        if self.seen == WARM_UP {
            self.cpu_at_start = process_cpu();
            self.compute_cpu = Duration::ZERO;
            self.compute.clear();
        }
        if let Some(last) = self.last.filter(|_| self.seen > WARM_UP) {
            self.intervals.push(now - last);
        }
        self.last = Some(now);
        if self.intervals.len() == self.frames {
            return Step::Done;
        }
        self.seen += 1;
        // A slow sweep over 2 EV and back. Every frame has a new value, so nothing can be served from a cache.
        Step::Exposure((self.seen as f64 * 0.037).sin())
    }

    /// Adds the time the picture took in this frame.
    pub fn computed(&mut self, cost: crate::picture::Cost) {
        self.compute.push(cost.wall);
        self.compute_cpu += cost.cpu;
    }

    /// The figures as one line of JSON.
    pub fn report(&self, toolkit: &str, pixels: (usize, usize)) -> String {
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let quantile = |values: &[Duration], q: f64| {
            let mut sorted = values.to_vec();
            sorted.sort_unstable();
            sorted
                .get(((sorted.len().saturating_sub(1)) as f64 * q).round() as usize)
                .copied()
                .map_or(f64::NAN, ms)
        };
        let cpu = process_cpu().saturating_sub(self.cpu_at_start);
        let frames = self.intervals.len() as f64;
        format!(
            "{{\"toolkit\":\"{toolkit}\",\"frames\":{},\"preview_px\":[{},{}],\"interval_ms\":{{\"p50\":{:.2},\"p95\":{:.2},\"p99\":{:.2}}},\
             \"over_17ms\":{},\"picture_ms_p50\":{:.2},\"cpu_ms_per_frame\":{:.2},\"toolkit_cpu_ms_per_frame\":{:.2},\
             \"first_frame_ms\":{:.0},\"rss_mb\":{:.0}}}",
            self.intervals.len(),
            pixels.0,
            pixels.1,
            quantile(&self.intervals, 0.5),
            quantile(&self.intervals, 0.95),
            quantile(&self.intervals, 0.99),
            self.intervals.iter().filter(|d| ms(**d) > 17.0).count(),
            quantile(&self.compute, 0.5),
            ms(cpu) / frames,
            ms(cpu.saturating_sub(self.compute_cpu)) / frames,
            self.first_frame.map_or(f64::NAN, ms),
            resident_mb().unwrap_or(f64::NAN),
        )
    }
}

/// Processor time of the whole process, all threads.
pub fn process_cpu() -> Duration {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a valid, writable timespec for the whole call, and the clock id is a constant Linux supports.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut time) };
    if result != 0 {
        return Duration::ZERO;
    }
    Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
}

/// Time since the kernel started this process, from `/proc`. Resolution is one clock tick, usually 10 ms.
fn process_age() -> Duration {
    let read = || -> Option<Duration> {
        let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
        // The second field may hold spaces, so count from the parenthesis that closes it: start time is field 22.
        let ticks: f64 = stat
            .rsplit_once(')')?
            .1
            .split_whitespace()
            .nth(19)?
            .parse()
            .ok()?;
        let uptime: f64 = std::fs::read_to_string("/proc/uptime")
            .ok()?
            .split_whitespace()
            .next()?
            .parse()
            .ok()?;
        Duration::try_from_secs_f64(uptime - ticks / 100.0).ok()
    };
    read().unwrap_or_default()
}

fn resident_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    line.split_whitespace()
        .nth(1)?
        .parse::<f64>()
        .ok()
        .map(|kb| kb / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_frames_after_the_warm_up() {
        let mut bench = Bench::new(12);
        let mut calls = 0;
        while bench.frame() != Step::Done {
            calls += 1;
        }
        assert_eq!(bench.intervals.len(), 12);
        assert_eq!(calls, WARM_UP + 12);
    }
}
