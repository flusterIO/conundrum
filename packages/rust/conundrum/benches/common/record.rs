//! Appends each run's results to `apps/website/cdrm/benchmark_data.csv` in the Fluster repo
//! (`FLUSTER_IOS_ROOT`), so they can be plotted as Conundrum grows.
//!
//! Criterion has no API for its results, so they're read from the JSON it saves for each benchmark.
//! All times are nanoseconds per compile.

use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::fixtures::Fixture;

/// One line of the CSV. Columns can't be added, renamed or reordered without also updating the
/// lines already saved.
#[derive(Serialize, Default)]
struct Row {
    /// The fixture's label.
    input_desc: String,
    /// When the run started, in milliseconds since 1970. The same for every row of a run.
    ctime: f64,
    /// What was measured: `full_parse` or `get_title`.
    benchmark: String,
    conundrum_version: String,
    /// Ends in `-dirty` when there were uncommitted changes.
    git_commit: String,
    mean_ns: f64,
    /// Bounds of the confidence interval (95%).
    mean_lower_ns: f64,
    mean_upper_ns: f64,
    median_ns: f64,
    median_lower_ns: f64,
    median_upper_ns: f64,
    /// The slope of time over iterations, Criterion's best estimate. Empty for slow benchmarks,
    /// which it samples without one.
    slope_ns: Option<f64>,
    slope_lower_ns: Option<f64>,
    slope_upper_ns: Option<f64>,
    std_dev_ns: f64,
    median_abs_dev_ns: f64,
    /// The fastest and slowest samples.
    min_ns: f64,
    max_ns: f64,
    samples: usize,
    iterations: f64,
    throughput_mib_per_s: f64,
    input_bytes: usize,
    /// Size of the compiled HTML, and how many warnings compiling gave. If these change, the time
    /// may have changed because the output did.
    output_bytes: usize,
    warnings: usize,
}

/// Criterion's `estimates.json`.
#[derive(Deserialize)]
struct Estimates {
    mean: Estimate,
    median: Estimate,
    median_abs_dev: Estimate,
    slope: Option<Estimate>,
    std_dev: Estimate,
}

#[derive(Deserialize)]
struct Estimate {
    point_estimate: f64,
    confidence_interval: ConfidenceInterval,
}

#[derive(Deserialize)]
struct ConfidenceInterval {
    lower_bound: f64,
    upper_bound: f64,
}

/// Criterion's `sample.json`: the iterations in each sample, and the time they took together.
#[derive(Deserialize)]
struct Sample {
    iters: Vec<f64>,
    times: Vec<f64>,
}

pub struct BenchmarkLog {
    csv: PathBuf,
    started: SystemTime,
}

impl BenchmarkLog {
    /// The log in the Fluster repo.
    pub fn in_fluster_repo() -> BenchmarkLog {
        let root = std::env::var("FLUSTER_IOS_ROOT").expect("Set FLUSTER_IOS_ROOT to the Fluster repo, where benchmark results are saved.");
        BenchmarkLog::start(Path::new(&root).join("apps/website/cdrm/benchmark_data.csv"))
    }

    /// Starts a run. Panics if its results couldn't be saved to `csv`, rather than finding out
    /// after minutes of benchmarks.
    pub fn start(csv: PathBuf) -> BenchmarkLog {
        let folder = csv.parent().expect("The CSV is in a folder");
        assert!(folder.is_dir(), "{} doesn't exist, so benchmark results can't be saved there.", folder.display());
        let log = BenchmarkLog { csv, started: SystemTime::now() };
        if let Some(header) = log.saved().lines().next() {
            assert_eq!(header,
                       header_line(),
                       "The columns of {} aren't the ones this benchmark saves. Update the file first.",
                       log.csv.display());
        }
        log
    }

    /// Appends a row for every benchmark that ran since [`BenchmarkLog::start`]. Ones left out by a
    /// filter are skipped, though Criterion still has their older results.
    pub fn append(&self, criterion_dir: &Path, benchmarks: &[&str], fixtures: &[Fixture]) {
        let ctime = self.started.duration_since(UNIX_EPOCH).expect("The clock is past 1970").as_millis() as f64;
        let commit = git_commit();
        let mut rows = Vec::new();
        for benchmark in benchmarks {
            for fixture in fixtures {
                let results = criterion_dir.join(benchmark).join(fixture.id).join("new");
                if self.is_from_this_run(&results.join("estimates.json")) {
                    rows.push(Row { ctime,
                                    git_commit: commit.clone(),
                                    ..row(benchmark, fixture, &results) });
                }
            }
        }
        if rows.is_empty() {
            eprintln!("No new benchmark results to save. (Results are only saved by `cargo bench`, not `cargo criterion`.)");
            return;
        }

        let saved = self.saved();
        let mut file = OpenOptions::new().create(true).append(true).open(&self.csv).expect("The CSV can be written");
        if !saved.is_empty() && !saved.ends_with('\n') {
            std::io::Write::write_all(&mut file, b"\n").expect("The CSV can be written");
        }
        let mut writer = csv::WriterBuilder::new().has_headers(saved.is_empty()).from_writer(file);
        for row in &rows {
            writer.serialize(row).expect("The CSV can be written");
        }
        writer.flush().expect("The CSV can be written");
        eprintln!("Added {} rows to {}", rows.len(), self.csv.display());
    }

    /// What the CSV holds now, or nothing if it doesn't exist yet.
    fn saved(&self) -> String {
        match fs::read_to_string(&self.csv) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => panic!("Couldn't read {}: {e}", self.csv.display()),
        }
    }

    fn is_from_this_run(&self, file: &Path) -> bool {
        fs::metadata(file).and_then(|m| m.modified()).is_ok_and(|modified| modified >= self.started)
    }
}

fn row(benchmark: &str, fixture: &Fixture, results: &Path) -> Row {
    let estimates: Estimates = read_json(&results.join("estimates.json"));
    let sample: Sample = read_json(&results.join("sample.json"));
    let per_iteration = || sample.times.iter().zip(&sample.iters).map(|(time, iters)| time / iters);
    let compiled = fixture.compile();
    let mean = estimates.mean.point_estimate;
    let slope = estimates.slope.as_ref();
    Row { input_desc: fixture.label.to_string(),
          benchmark: benchmark.to_string(),
          conundrum_version: env!("CARGO_PKG_VERSION").to_string(),
          mean_ns: mean,
          mean_lower_ns: estimates.mean.confidence_interval.lower_bound,
          mean_upper_ns: estimates.mean.confidence_interval.upper_bound,
          median_ns: estimates.median.point_estimate,
          median_lower_ns: estimates.median.confidence_interval.lower_bound,
          median_upper_ns: estimates.median.confidence_interval.upper_bound,
          slope_ns: slope.map(|s| s.point_estimate),
          slope_lower_ns: slope.map(|s| s.confidence_interval.lower_bound),
          slope_upper_ns: slope.map(|s| s.confidence_interval.upper_bound),
          std_dev_ns: estimates.std_dev.point_estimate,
          median_abs_dev_ns: estimates.median_abs_dev.point_estimate,
          min_ns: per_iteration().fold(f64::INFINITY, f64::min),
          max_ns: per_iteration().fold(0.0, f64::max),
          samples: sample.times.len(),
          iterations: sample.iters.iter().sum(),
          throughput_mib_per_s: fixture.content.len() as f64 / (1024.0 * 1024.0) / (mean / 1e9),
          input_bytes: fixture.content.len(),
          output_bytes: compiled.content.len(),
          warnings: compiled.warnings.len(),
          ..Default::default() }
}

fn header_line() -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.serialize(Row::default()).expect("A row can be written");
    let text = String::from_utf8(writer.into_inner().expect("A row can be written")).expect("Column names are UTF-8");
    text.lines().next().unwrap_or_default().to_string()
}

fn read_json<T: DeserializeOwned>(path: &Path) -> T {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("Couldn't read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("Couldn't read {}: {e}", path.display()))
}

/// Empty when git isn't available.
fn git_commit() -> String {
    Command::new("git").args(["describe", "--always", "--dirty", "--exclude=*"])
                       .current_dir(env!("CARGO_MANIFEST_DIR"))
                       .output()
                       .ok()
                       .filter(|output| output.status.success())
                       .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
                       .unwrap_or_default()
}
