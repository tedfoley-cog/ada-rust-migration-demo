/// Minimal logging abstraction for subsystem diagnostics.
///
/// Severity levels follow MIL-STD-1553 / common defense conventions.

use std::sync::Mutex;

/// Log severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Severity::Debug => "DEBUG",
            Severity::Info => "INFO",
            Severity::Warning => "WARNING",
            Severity::Error => "ERROR",
            Severity::Critical => "CRITICAL",
        };
        write!(f, "{}", s)
    }
}

static MIN_LEVEL: Mutex<Severity> = Mutex::new(Severity::Info);

/// Write a log entry to standard output if the level meets the threshold.
pub fn log(level: Severity, module: &str, message: &str) {
    let min = *MIN_LEVEL.lock().unwrap();
    if level >= min {
        println!("[{}] {}: {}", level, module, message);
    }
}

/// Messages below this level are suppressed.
pub fn set_level(level: Severity) {
    *MIN_LEVEL.lock().unwrap() = level;
}

/// Return the current minimum severity level.
pub fn current_level() -> Severity {
    *MIN_LEVEL.lock().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Debug < Severity::Info);
        assert!(Severity::Info < Severity::Warning);
        assert!(Severity::Warning < Severity::Error);
        assert!(Severity::Error < Severity::Critical);
    }

    #[test]
    fn test_severity_display() {
        assert_eq!(format!("{}", Severity::Debug), "DEBUG");
        assert_eq!(format!("{}", Severity::Info), "INFO");
        assert_eq!(format!("{}", Severity::Warning), "WARNING");
        assert_eq!(format!("{}", Severity::Error), "ERROR");
        assert_eq!(format!("{}", Severity::Critical), "CRITICAL");
    }

    #[test]
    fn test_set_and_get_level() {
        set_level(Severity::Warning);
        assert_eq!(current_level(), Severity::Warning);
        set_level(Severity::Info);
        assert_eq!(current_level(), Severity::Info);
    }

    #[test]
    fn test_log_does_not_panic() {
        set_level(Severity::Debug);
        log(Severity::Info, "test_module", "test message");
        log(Severity::Debug, "test_module", "debug message");
    }
}
