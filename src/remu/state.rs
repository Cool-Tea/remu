#[derive(Debug, Clone, Copy)]
pub enum REMUState {
    Running { pc: u32 },
    Halted { pc: u32, ret_code: u32 },
}

impl PartialEq for REMUState {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Running { .. }, Self::Running { .. })
                | (Self::Halted { .. }, Self::Halted { .. })
        )
    }
}
