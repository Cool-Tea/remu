#[derive(Debug, Clone)]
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
        let (cmd, args) = match input.split_once(' ') {
            Some((cmd, args)) => (cmd.trim(), args.trim()),
            None => (input.trim(), ""),
        };
        match cmd {
            "help" => Some(REMUCommand::Help),
            "c" => Some(REMUCommand::Continue),
            "q" => Some(REMUCommand::Quit),
            "s" => {
                let count = args.parse().unwrap_or(1);
                Some(REMUCommand::Step { count })
            }
            "info" => match args {
                "r" => Some(REMUCommand::InfoRegs),
                "p" => Some(REMUCommand::InfoPoints),
                _ => None,
            },
            "x" => {
                let (len, expr) = args.split_once(' ')?;
                let len = len.parse().ok()?;
                Some(REMUCommand::Scan {
                    expr: expr.to_string(),
                    len,
                })
            }
            "p" => Some(REMUCommand::Print {
                expr: args.to_string(),
            }),
            "w" => Some(REMUCommand::Watchpoint {
                expr: args.to_string(),
            }),
            "b" => Some(REMUCommand::Breakpoint {
                expr: args.to_string(),
            }),
            "d" => {
                let id = args.parse().ok()?;
                Some(REMUCommand::Deletepoint { id })
            }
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
        x [len] [expr] - Examine memory at address (from expr) with length len
        p [expr] - Print the value of an expression
        w [expr] - Set a watchpoint for an expression
        b [expr] - Set a breakpoint for an expression
        d [id] - Delete a breakpoint/watchpoint by ID"
    }
}
