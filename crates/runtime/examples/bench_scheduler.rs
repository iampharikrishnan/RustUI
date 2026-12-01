use fastui_runtime::{Effect, batch, signal};
use std::cell::Cell;
use std::hint::black_box;
use std::rc::Rc;
use std::time::Instant;

fn percentile(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * pct).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn summarize(label: &str, samples_us: &mut [f64], effect_runs: usize) -> String {
    samples_us.sort_by(|a, b| a.total_cmp(b));
    let min = samples_us[0];
    let p50 = percentile(samples_us, 0.50);
    let p95 = percentile(samples_us, 0.95);
    let p99 = percentile(samples_us, 0.99);
    let max = samples_us[samples_us.len() - 1];
    format!(
        "\"{label}\": {{\"samples\": {}, \"effectRuns\": {effect_runs}, \"minUs\": {min:.2}, \"p50Us\": {p50:.2}, \"p95Us\": {p95:.2}, \"p99Us\": {p99:.2}, \"maxUs\": {max:.2}}}",
        samples_us.len()
    )
}

fn main() {
    const SAMPLES: usize = 25;
    const UPDATES: i32 = 1000;

    // 1. Direct 1000 updates -> 1 effect
    let mut direct_1_samples = Vec::with_capacity(SAMPLES);
    let mut direct_1_runs = 0usize;
    for _ in 0..SAMPLES {
        let count = signal(0);
        let runs = Rc::new(Cell::new(0usize));
        let sink = Rc::new(Cell::new(0i32));
        let _eff = Effect::new({
            let count = count.clone();
            let runs = Rc::clone(&runs);
            let sink = Rc::clone(&sink);
            move || {
                runs.set(runs.get() + 1);
                sink.set(count.get());
            }
        });
        let start = Instant::now();
        for i in 1..=UPDATES {
            count.set(i);
        }
        black_box(sink.get());
        direct_1_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        direct_1_runs = runs.get();
    }

    // 2. Batched 1000 updates -> 1 effect (coalesced to 1 rerun)
    let mut batched_1_samples = Vec::with_capacity(SAMPLES);
    let mut batched_1_runs = 0usize;
    for _ in 0..SAMPLES {
        let count = signal(0);
        let runs = Rc::new(Cell::new(0usize));
        let sink = Rc::new(Cell::new(0i32));
        let _eff = Effect::new({
            let count = count.clone();
            let runs = Rc::clone(&runs);
            let sink = Rc::clone(&sink);
            move || {
                runs.set(runs.get() + 1);
                sink.set(count.get());
            }
        });
        let start = Instant::now();
        batch(|| {
            for i in 1..=UPDATES {
                count.set(i);
            }
        });
        black_box(sink.get());
        batched_1_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        batched_1_runs = runs.get();
    }

    // 3. Direct 1000 distinct signals -> 1000 distinct effects (measures queue vs direct overhead)
    let mut direct_many_samples = Vec::with_capacity(SAMPLES);
    let mut direct_many_runs = 0usize;
    for _ in 0..SAMPLES {
        let signals: Vec<_> = (0..UPDATES).map(signal).collect();
        let runs = Rc::new(Cell::new(0usize));
        let _effects: Vec<_> = signals
            .iter()
            .map(|sig| {
                let sig = sig.clone();
                let runs = Rc::clone(&runs);
                Effect::new(move || {
                    runs.set(runs.get() + 1);
                    black_box(sig.get());
                })
            })
            .collect();
        let start = Instant::now();
        for (idx, sig) in signals.iter().enumerate() {
            sig.set(idx as i32 + 1);
        }
        direct_many_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        direct_many_runs = runs.get();
    }

    // 4. Batched 1000 distinct signals -> 1000 distinct effects
    let mut batched_many_samples = Vec::with_capacity(SAMPLES);
    let mut batched_many_runs = 0usize;
    for _ in 0..SAMPLES {
        let signals: Vec<_> = (0..UPDATES).map(signal).collect();
        let runs = Rc::new(Cell::new(0usize));
        let _effects: Vec<_> = signals
            .iter()
            .map(|sig| {
                let sig = sig.clone();
                let runs = Rc::clone(&runs);
                Effect::new(move || {
                    runs.set(runs.get() + 1);
                    black_box(sig.get());
                })
            })
            .collect();
        let start = Instant::now();
        batch(|| {
            for (idx, sig) in signals.iter().enumerate() {
                sig.set(idx as i32 + 1);
            }
        });
        batched_many_samples.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        batched_many_runs = runs.get();
    }

    println!(
        "{{\n  {},\n  {},\n  {},\n  {}\n}}",
        summarize(
            "direct1000Updates1Effect",
            &mut direct_1_samples,
            direct_1_runs
        ),
        summarize(
            "batched1000Updates1Effect",
            &mut batched_1_samples,
            batched_1_runs
        ),
        summarize(
            "direct1000Signals1000Effects",
            &mut direct_many_samples,
            direct_many_runs
        ),
        summarize(
            "batched1000Signals1000Effects",
            &mut batched_many_samples,
            batched_many_runs
        ),
    );
}
