//! Undo and redo in which one complete movement is one step (DEV-22).

use crate::controls::Values;

/// The steps so far. Going back and editing adds a step and deletes none, as DEV-22 asks.
#[derive(Clone, Debug)]
pub struct History {
    steps: Vec<Values>,
    at: usize,
}

impl Default for History {
    fn default() -> Self {
        History {
            steps: vec![Values::default()],
            at: 0,
        }
    }
}

impl History {
    /// Records the end of a movement. A movement that changed nothing adds no step.
    pub fn commit(&mut self, values: Values) {
        if self.steps[self.at] == values {
            return;
        }
        // Editing after an undo first records the state gone back to, so the undone steps stay reachable.
        if self.at + 1 < self.steps.len() {
            self.steps.push(self.steps[self.at]);
        }
        self.steps.push(values);
        self.at = self.steps.len() - 1;
    }

    pub fn can_undo(&self) -> bool {
        self.at > 0
    }

    pub fn can_redo(&self) -> bool {
        self.at + 1 < self.steps.len()
    }

    pub fn undo(&mut self) -> Values {
        self.at = self.at.saturating_sub(1);
        self.steps[self.at]
    }

    pub fn redo(&mut self) -> Values {
        self.at = (self.at + 1).min(self.steps.len() - 1);
        self.steps[self.at]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Slider;

    fn at(exposure: f64) -> Values {
        let mut values = Values::default();
        values.set(Slider::Exposure, exposure);
        values
    }

    #[test]
    fn editing_after_an_undo_keeps_the_undone_step() {
        let mut history = History::default();
        history.commit(at(1.0));
        history.commit(at(1.0));
        assert_eq!(history.undo(), Values::default());
        history.commit(at(2.0));
        assert!(!history.can_redo());
        assert_eq!(history.undo(), Values::default());
        assert_eq!(history.undo(), at(1.0));
        assert_eq!(history.undo(), Values::default());
        assert!(!history.can_undo());
    }
}
