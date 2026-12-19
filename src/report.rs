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
                "  {}% p = {}\n",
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

    final_report
}
