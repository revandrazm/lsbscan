use std::path::PathBuf;
use std::process::Command;

use lsbscan::{ScanConfig, scan};

const PHOTOS: [&str; 3] = ["photo1", "photo2", "photo3"];

fn fixture(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(relative)
}

fn estimates(relative: &str) -> Vec<Option<u8>> {
    let config = ScanConfig::new(0.95, 5).unwrap();
    let report = scan(&fixture(relative), &config).unwrap();
    report
        .reports()
        .iter()
        .map(|channel| channel.estimated_percent())
        .collect()
}

fn assert_estimates_between(relative: &str, low: u8, high: u8) {
    for estimate in estimates(relative) {
        let percent = estimate.unwrap_or_else(|| panic!("{relative}: channel not flagged"));
        assert!(
            (low..=high).contains(&percent),
            "{relative}: estimate {percent}% not in {low}..={high}"
        );
    }
}

fn exit_code(relative: &str) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_lsbscan"))
        .arg(fixture(relative))
        .output()
        .unwrap()
        .status
        .code()
}

#[test]
fn clean_photos_are_not_flagged() {
    for photo in PHOTOS {
        let relative = format!("clean/{photo}.png");
        assert!(
            estimates(&relative).iter().all(Option::is_none),
            "{relative} was flagged"
        );
    }
}

#[test]
fn full_payload_is_detected() {
    for photo in PHOTOS {
        assert_estimates_between(&format!("stego/{photo}_100.png"), 95, 100);
    }
}

#[test]
fn half_payload_is_detected() {
    for photo in PHOTOS {
        assert_estimates_between(&format!("stego/{photo}_050.png"), 45, 55);
    }
}

#[test]
fn quarter_payload_is_detected() {
    for photo in PHOTOS {
        assert_estimates_between(&format!("stego/{photo}_025.png"), 20, 30);
    }
}

#[test]
fn exit_codes_follow_the_contract() {
    assert_eq!(exit_code("clean/photo1.png"), Some(0));
    assert_eq!(exit_code("stego/photo1_100.png"), Some(1));
    assert_eq!(exit_code("missing.png"), Some(2));
}
