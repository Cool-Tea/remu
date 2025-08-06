#[derive(Debug, Clone)]
pub enum DBPoint {
    Breakpoint { addr: u32, cond: Option<String> },
    Watchpoint { expr: String, old: u32 },
}

impl DBPoint {
    pub fn new_breakpoint(addr: u32, cond: Option<String>) -> Self {
        DBPoint::Breakpoint { addr, cond }
    }

    pub fn new_watchpoint(expr: String, old: u32) -> Self {
        DBPoint::Watchpoint { expr, old }
    }
}
