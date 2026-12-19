use crate::{ScanConfig, ScanReport};
use std::path::Path;

pub fn report(path: &Path, config: &ScanConfig, report: &ScanReport) -> String {
    let mut final_report = String::new();

    final_report.push_str(&format!(
        "{}, {} x {}, {} pixels\n",
        path.display(),
        report.width(),
        report.height(),
        report.width() * report.height()
    ));

    final_report.push_str(&format!(
        "threshold {}, step {}\n",
        config.threshold(),
        config.step()
    ));

    for current_report in report.reports().iter() {
        final_report.push_str(&format!("{}\n", current_report.channel()));

        for window in current_report.windows().iter() {
            final_report.push_str(&format!(
                "\t{}% p = {}\n",
                window.percent(),
                window
                    .chi_square()
                    .map_or("insufficient".to_string(), |result| format!(
                        "{:.4}",
                        result.p_value()
                    ))
            ));
        }
    }

    for current_report in report.reports().iter() {
        final_report.push_str(&format!("{}:\t", current_report.channel()));

        if current_report.analyzed() {
            final_report.push_str(
                &current_report
                    .estimated_percent()
                    .map_or("clean\n".to_string(), |result| {
                        format!("flagged, ~{}% embedded\n", result)
                    }),
            );
        } else {
            final_report.push_str("not enough data\n");
        }
    }

    if report.embedded() {
        final_report.push_str("Result: hidden data detected\n");
    } else if report.analyzed() {
        final_report.push_str("Result: no hidden data detected\n");
    } else {
        final_report.push_str("Result: not enough data to determine a conclusion\n");
    }

    final_report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::chi_square::ChannelReport;
    use crate::image_io::Channel;

    fn balanced() -> Vec<u8> {
        (0..40_000).map(|i| (i % 256) as u8).collect()
    }

    fn skewed() -> Vec<u8> {
        (0..40_000).map(|i| ((i % 128) * 2) as u8).collect()
    }

    fn scan_report(red: &[u8], green: &[u8], blue: &[u8], config: &ScanConfig) -> ScanReport {
        ScanReport {
            width: 200,
            height: 200,
            reports: [
                ChannelReport::scan(Channel::Red, red, config),
                ChannelReport::scan(Channel::Green, green, config),
                ChannelReport::scan(Channel::Blue, blue, config),
            ],
        }
    }

    #[test]
    fn embedded_report_shows_detected_verdict() {
        let config = ScanConfig::new(0.95, 5).unwrap();
        let scan = scan_report(&balanced(), &skewed(), &skewed(), &config);
        let text = report(Path::new("test.png"), &config, &scan);

        assert!(text.contains("Red:\tflagged, ~100% embedded"));
        assert!(text.contains("Green:\tclean"));
        assert!(text.ends_with("Result: hidden data detected\n"));
    }

    #[test]
    fn clean_report_shows_no_data_verdict() {
        let config = ScanConfig::new(0.95, 5).unwrap();
        let scan = scan_report(&skewed(), &skewed(), &skewed(), &config);
        let text = report(Path::new("test.png"), &config, &scan);

        assert!(text.ends_with("Result: no hidden data detected\n"));
    }

    #[test]
    fn tiny_report_shows_not_enough_data() {
        let config = ScanConfig::new(0.95, 5).unwrap();
        let tiny = vec![10; 8];
        let scan = scan_report(&tiny, &tiny, &tiny, &config);
        let text = report(Path::new("test.png"), &config, &scan);

        assert!(text.contains("Red:\tnot enough data"));
        assert!(text.ends_with("Result: not enough data to determine a conclusion\n"));
    }
}
