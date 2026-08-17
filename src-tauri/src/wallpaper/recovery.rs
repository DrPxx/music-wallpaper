use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AttachPhase {
    Detached,
    Attaching,
    Attached,
    Lost,
    Reattaching,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttachState {
    pub phase: AttachPhase,
    pub fail_count: u32,
    pub last_error: Option<String>,
}

impl Default for AttachState {
    fn default() -> Self {
        Self {
            phase: AttachPhase::Detached,
            fail_count: 0,
            last_error: None,
        }
    }
}

impl AttachState {
    pub const MAX_FAILS: u32 = 5;

    pub fn begin_attach(&mut self) {
        self.phase = if matches!(self.phase, AttachPhase::Lost | AttachPhase::Reattaching) {
            AttachPhase::Reattaching
        } else {
            AttachPhase::Attaching
        };
    }

    pub fn attached(&mut self) {
        self.phase = AttachPhase::Attached;
        self.fail_count = 0;
        self.last_error = None;
    }

    pub fn mark_lost(&mut self) {
        if self.phase == AttachPhase::Attached {
            self.phase = AttachPhase::Lost;
        }
    }

    pub fn fail(&mut self, message: impl Into<String>) {
        self.fail_count = self.fail_count.saturating_add(1);
        self.last_error = Some(message.into());
        self.phase = if self.fail_count >= Self::MAX_FAILS {
            AttachPhase::Failed
        } else {
            AttachPhase::Lost
        };
    }

    pub fn detach(&mut self) {
        self.phase = AttachPhase::Detached;
        self.fail_count = 0;
        self.last_error = None;
    }

    pub fn can_retry(&self) -> bool {
        self.phase != AttachPhase::Failed && self.fail_count < Self::MAX_FAILS
    }

    pub fn backoff_ms(&self) -> u64 {
        2000u64.saturating_mul(2u64.saturating_pow(self.fail_count.min(4)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_stops_after_max_failures() {
        let mut state = AttachState::default();
        state.begin_attach();
        assert_eq!(state.phase, AttachPhase::Attaching);
        state.attached();
        state.mark_lost();
        assert_eq!(state.phase, AttachPhase::Lost);
        for _ in 0..AttachState::MAX_FAILS {
            state.fail("lost");
        }
        assert_eq!(state.phase, AttachPhase::Failed);
        assert!(!state.can_retry());
        assert!(state.backoff_ms() >= 2000);
    }

    #[test]
    fn detach_resets_failures() {
        let mut state = AttachState::default();
        state.fail("x");
        state.detach();
        assert_eq!(state.phase, AttachPhase::Detached);
        assert_eq!(state.fail_count, 0);
    }
}
