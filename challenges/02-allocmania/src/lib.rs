// ============================================================================
// perf-dojo / Challenge 02: Allocation Mania
// ============================================================================
//
// A data pipeline that parses sensor readings, transforms them, computes
// statistics, and generates a report. It works correctly but allocates
// memory like there's no tomorrow.
//
// YOUR MISSION:
//   Profile with `dhat` or `heaptrack` to find allocation hotspots.
//   Reduce total allocations by 80%+ without changing the output.
//
// There are at least 7 allocation anti-patterns in this code.
//
// ============================================================================

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SensorReading {
    pub sensor_id: String,
    pub timestamp: String,
    pub value: f64,
    pub unit: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NormalizedReading {
    pub sensor_id: String,
    pub timestamp: String,
    pub value_celsius: f64,
    pub tags: Vec<String>,
    pub quality: String,
}

#[derive(Debug)]
pub struct SensorStats {
    pub sensor_id: String,
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub stddev: f64,
    pub quality_distribution: HashMap<String, usize>,
}

// ============================================================================
// Stage 1: Parse raw CSV lines into SensorReadings
// ============================================================================

/// Parse CSV-like lines into SensorReadings.
///
/// 🐌 ANTI-PATTERN: Allocates a new Vec<String> (via split + collect) per line.
/// 🐌 ANTI-PATTERN: Clones the tags string and then splits it again.
/// 🐌 ANTI-PATTERN: No pre-allocation of the result Vec.
pub fn parse_readings(lines: &[String]) -> Vec<SensorReading> {
    let mut readings = Vec::new(); // No capacity hint

    for line in lines {
        let parts: Vec<String> = line.split(',').map(|s| s.to_string()).collect();
        if parts.len() < 5 {
            continue;
        }

        let tags_str = parts[4].clone();
        let tags: Vec<String> = tags_str.split(';').map(|s| s.to_string()).collect();

        readings.push(SensorReading {
            sensor_id: parts[0].clone(),
            timestamp: parts[1].clone(),
            value: parts[2].parse().unwrap_or(0.0),
            unit: parts[3].clone(),
            tags,
        });
    }

    readings
}

// ============================================================================
// Stage 2: Normalize readings (convert units, classify quality)
// ============================================================================

/// Normalize readings to Celsius and classify quality.
///
/// 🐌 ANTI-PATTERN: Clones the entire SensorReading, then builds a new struct from it.
/// 🐌 ANTI-PATTERN: Allocates a new String for quality on every reading.
/// 🐌 ANTI-PATTERN: Clones the tags Vec for every reading.
pub fn normalize_readings(readings: &[SensorReading]) -> Vec<NormalizedReading> {
    let mut normalized = Vec::new();

    for reading in readings {
        let celsius = match reading.unit.as_str() {
            "F" | "fahrenheit" => (reading.value - 32.0) * 5.0 / 9.0,
            "K" | "kelvin" => reading.value - 273.15,
            _ => reading.value,
        };

        let quality = classify_quality(celsius);

        normalized.push(NormalizedReading {
            sensor_id: reading.sensor_id.clone(),
            timestamp: reading.timestamp.clone(),
            value_celsius: celsius,
            tags: reading.tags.clone(),
            quality,
        });
    }

    normalized
}

/// Classify a temperature reading's quality.
///
/// 🐌 ANTI-PATTERN: Returns a heap-allocated String for what is effectively an enum.
fn classify_quality(value: f64) -> String {
    if value < -40.0 || value > 60.0 {
        "suspect".to_string()
    } else if value < -20.0 || value > 45.0 {
        "marginal".to_string()
    } else {
        "good".to_string()
    }
}

// ============================================================================
// Stage 3: Aggregate into per-sensor statistics
// ============================================================================

/// Compute statistics per sensor.
///
/// 🐌 ANTI-PATTERN: Groups readings by cloning sensor_id into a HashMap key each time.
/// 🐌 ANTI-PATTERN: Collects all values into a Vec<f64> per sensor, then iterates
///    multiple times (once for min, once for max, once for mean, once for stddev).
pub fn compute_stats(readings: &[NormalizedReading]) -> Vec<SensorStats> {
    // Group by sensor
    let mut groups: HashMap<String, Vec<f64>> = HashMap::new();
    let mut quality_groups: HashMap<String, HashMap<String, usize>> = HashMap::new();

    for reading in readings {
        groups
            .entry(reading.sensor_id.clone())
            .or_insert_with(Vec::new)
            .push(reading.value_celsius);

        *quality_groups
            .entry(reading.sensor_id.clone())
            .or_insert_with(HashMap::new)
            .entry(reading.quality.clone())
            .or_insert(0) += 1;
    }

    let mut stats = Vec::new();
    for (sensor_id, values) in &groups {
        let count = values.len();

        // Iterate the full Vec 4 separate times for 4 aggregates
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = values.iter().sum();
        let mean = sum / count as f64;
        let variance: f64 = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count as f64;
        let stddev = variance.sqrt();

        stats.push(SensorStats {
            sensor_id: sensor_id.clone(),
            count,
            min,
            max,
            mean,
            stddev,
            quality_distribution: quality_groups.remove(sensor_id).unwrap_or_default(),
        });
    }

    stats.sort_by(|a, b| a.sensor_id.cmp(&b.sensor_id));
    stats
}

// ============================================================================
// Full pipeline
// ============================================================================

/// Run the full pipeline: parse → normalize → aggregate.
pub fn run_pipeline(raw_lines: &[String]) -> Vec<SensorStats> {
    let readings = parse_readings(raw_lines);
    let normalized = normalize_readings(&readings);
    compute_stats(&normalized)
}

// ============================================================================
// Test data generator
// ============================================================================

pub fn generate_test_data(num_sensors: usize, readings_per_sensor: usize) -> Vec<String> {
    use std::fmt::Write;

    let units = ["C", "F", "K"];
    let tag_sets = ["indoor;primary", "outdoor;secondary", "lab;calibrated;primary"];

    let mut lines = Vec::with_capacity(num_sensors * readings_per_sensor);
    let mut rng_state: u64 = 42;

    for sensor in 0..num_sensors {
        for reading in 0..readings_per_sensor {
            // Simple LCG for deterministic "random" values
            rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let temp = -20.0 + (rng_state % 8000) as f64 / 100.0;
            let unit = units[(rng_state / 100 % 3) as usize];
            let tags = tag_sets[(rng_state / 1000 % 3) as usize];

            let mut line = String::new();
            write!(
                &mut line,
                "sensor_{:04},{}-{:06},{:.2},{},{}",
                sensor,
                "2024-01-15T10:00:00Z",
                reading,
                temp,
                unit,
                tags
            )
            .unwrap();
            lines.push(line);
        }
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_correctness() {
        let data = generate_test_data(3, 100);
        let stats = run_pipeline(&data);
        assert_eq!(stats.len(), 3);
        for s in &stats {
            assert_eq!(s.count, 100);
            assert!(s.min <= s.mean);
            assert!(s.mean <= s.max);
            assert!(s.stddev >= 0.0);
        }
    }

    #[test]
    fn test_unit_conversion() {
        let lines = vec![
            "s1,2024-01-01,212.0,F,tag1".to_string(),  // 100°C
            "s2,2024-01-01,373.15,K,tag1".to_string(),  // 100°C
            "s3,2024-01-01,100.0,C,tag1".to_string(),   // 100°C
        ];
        let readings = parse_readings(&lines);
        let normalized = normalize_readings(&readings);
        for r in &normalized {
            assert!((r.value_celsius - 100.0).abs() < 0.01);
        }
    }
}
