#[derive(Debug, Clone, Copy)]
pub enum State {
    Running { pc: u32 },
    Stopped { pc: u32 },
    Halted { pc: u32, ret_code: u32 },
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Running { .. }, Self::Running { .. })
                | (Self::Stopped { .. }, Self::Stopped { .. })
                | (Self::Halted { .. }, Self::Halted { .. })
        )
    }
}
