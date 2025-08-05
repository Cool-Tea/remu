pub enum REMUCommand {
    Help,
    Continue,
    Quit,
    Step { count: u32 },
    InfoRegs,
    InfoPoints,
    Scan { expr: String, len: u32 },
    Print { expr: String },
    Watchpoint { expr: String },
    Breakpoint { expr: String },
    Deletepoint { id: u32 },
}

impl REMUCommand {
    pub fn parse(input: &str) -> Option<Self> {
        let parts: Vec<&str> = input.split_whitespace().collect();
        match parts.as_slice() {
            ["help"] => Some(Self::Help),
            ["c"] => Some(Self::Continue),
            ["q"] => Some(Self::Quit),
            ["s"] => Some(Self::Step { count: 1 }),
            ["s", count] => {
                if let Ok(count) = count.parse::<u32>() {
                    Some(Self::Step { count })
                } else {
                    println!("Invalid step count: {count}");
                    None
                }
            }
            ["info", "r"] => Some(Self::InfoRegs),
            ["info", "p"] => Some(Self::InfoPoints),
            ["x", len, expr] => Some(Self::Scan {
                expr: expr.to_string(),
                len: len.parse().ok()?,
            }),
            ["p", expr] => Some(Self::Print {
                expr: expr.to_string(),
            }),
            ["w", expr] => Some(Self::Watchpoint {
                expr: expr.to_string(),
            }),
            ["b", expr] => Some(Self::Breakpoint {
                expr: expr.to_string(),
            }),
            ["d", id] => Some(Self::Deletepoint {
                id: id.parse().ok()?,
            }),
            _ => None,
        }
    }

    pub fn help_msg() -> &'static str {
        "Available commands:
        help - Show this help message
        c - Continue execution
        q - Quit the debugger
        s [count] - Step through instructions (default count is 1)
        info r - Show register information
        info p - Show breakpoint/watchpoint information
        x [len] [address] - Examine memory at address with length len
        p [expression] - Print the value of an expression
        w [expression] - Set a watchpoint for an expression
        b [expression] - Set a breakpoint for an expression
        d [id] - Delete a breakpoint/watchpoint by ID"
    }
}
