#[derive(Debug, Clone)]
pub enum Command {
    Help,
    Continue,
    Quit,
    Step { count: u32 },
    InfoRegs,
    InfoPoints,
    Scan { expr: String, len: u32 },
    Print { expr: String },
    Watchpoint { expr: String },
    Breakpoint { expr: String, cond: Option<String> },
    Deletepoint { id: u32 },
    List { expr: Option<String> },
}

impl Command {
    pub fn parse(input: &str) -> Option<Self> {
        let (cmd, args) = match input.split_once(' ') {
            Some((cmd, args)) => (cmd.trim(), args.trim()),
            None => (input.trim(), ""),
        };
        match cmd {
            "help" => Some(Command::Help),
            "c" => Some(Command::Continue),
            "q" => Some(Command::Quit),
            "s" => {
                let count = args.parse().unwrap_or(1);
                Some(Command::Step { count })
            }
            "info" => match args {
                "r" => Some(Command::InfoRegs),
                "p" => Some(Command::InfoPoints),
                _ => None,
            },
            "x" => {
                let (len, expr) = args.split_once(' ')?;
                let len = len.parse().ok()?;
                Some(Command::Scan {
                    expr: expr.to_string(),
                    len,
                })
            }
            "p" => Some(Command::Print {
                expr: args.to_string(),
            }),
            "w" => Some(Command::Watchpoint {
                expr: args.to_string(),
            }),
            "b" => match args.split_once("if") {
                Some((expr, cond)) => Some(Command::Breakpoint {
                    expr: expr.trim().to_string(),
                    cond: Some(cond.trim().to_string()),
                }),
                None => Some(Command::Breakpoint {
                    expr: args.to_string(),
                    cond: None,
                }),
            },
            "d" => {
                let id = args.parse().ok()?;
                Some(Command::Deletepoint { id })
            }
            "l" => {
                if args.is_empty() {
                    Some(Command::List { expr: None })
                } else {
                    Some(Command::List {
                        expr: Some(args.to_string()),
                    })
                }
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
