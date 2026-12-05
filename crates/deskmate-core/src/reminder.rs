//! Reminder kinds (stand up, sit down, eye break) and the user's response to one
//! (done, snooze, skip, dismissed).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    Sitting,
    Standing,
}

impl Posture {
    pub fn other(self) -> Self {
        match self {
            Posture::Sitting => Posture::Standing,
            Posture::Standing => Posture::Sitting,
        }
    }
}

/// What the user is asked to do. A single reminder can combine a posture change
/// and an eye break when both fall due close together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    /// The posture to switch to, if this reminder includes a posture change.
    pub change_to: Option<Posture>,
    pub eye_break: bool,
}

impl Reminder {
    pub fn is_eye_only(&self) -> bool {
        self.eye_break && self.change_to.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Response {
    /// The user did it: switched posture and/or rested their eyes.
    Done,
    /// Ask again after the snooze time.
    Snooze,
    /// Not doing it this time: stay in the current posture and restart the timer.
    Skip,
    /// The notification was closed without choosing an action.
    Dismissed,
}
