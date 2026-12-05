//! Idle and screen-lock handling: pause timers while away, and count a long enough
//! absence as a completed break.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    /// Too short to count as a break (reading, thinking). Timers carry on as if
    /// the user never left.
    Short,
    /// Long enough to count as a real break. Eye timer resets and the posture is
    /// unknown until the user confirms it.
    Break,
}

pub fn classify(away_for: Duration, break_after: Duration) -> Absence {
    if away_for >= break_after {
        Absence::Break
    } else {
        Absence::Short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_is_inclusive() {
        let five = Duration::from_secs(300);
        assert_eq!(classify(Duration::from_secs(299), five), Absence::Short);
        assert_eq!(classify(five, five), Absence::Break);
    }
}
