use crate::mem::Memory;

// pub fn evaluate(expr: &str) -> Result<u32, String> {
//     let mapping = std::collections::HashMap::new();
//     evaluate_with_variables(expr, &mapping)
// }

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    LParen,
    RParen,
    Plus,
    Minus,
    Star,
    Slash,
    EqualEqual,
    BangEqual,
    And,
    Or,
    Number(u32),
    Identifier(String),
}

impl Token {
    pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let mut chars = input.chars().peekable();

        while let Some(c) = chars.next() {
            match c {
                '0'..='9' => {
                    let mut number = String::new();
                    number.push(c);
                    while let Some(&next) = chars.peek() {
                        if next.is_ascii_hexdigit() || next == 'x' {
                            chars.next();
                            number.push(next);
                        } else {
                            break;
                        }
                    }
                    let number = if number.starts_with("0x") {
                        u32::from_str_radix(number.strip_prefix("0x").unwrap(), 16)
                            .map_err(|_| "Invalid hexadecimal number".to_string())?
                    } else {
                        number
                            .parse()
                            .map_err(|_| "Invalid decimal number".to_string())?
                    };
                    tokens.push(Token::Number(number));
                }
                '+' => tokens.push(Token::Plus),
                '-' => tokens.push(Token::Minus),
                '*' => tokens.push(Token::Star),
                '/' => tokens.push(Token::Slash),
                '=' => {
                    if let Some('=') = chars.peek() {
                        chars.next(); // consume the '='
                        tokens.push(Token::EqualEqual);
                    } else {
                        return Err("Unexpected character after '='".to_string());
                    }
                }
                '!' => {
                    if let Some('=') = chars.peek() {
                        chars.next(); // consume the '='
                        tokens.push(Token::BangEqual);
                    } else {
                        return Err("Unexpected character after '!'".to_string());
                    }
                }
                '&' => {
                    if let Some('&') = chars.peek() {
                        chars.next(); // consume the '&'
                        tokens.push(Token::And);
                    } else {
                        return Err("Unexpected character after '&'".to_string());
                    }
                }
                '|' => {
                    if let Some('|') = chars.peek() {
                        chars.next(); // consume the '|'
                        tokens.push(Token::Or);
                    } else {
                        return Err("Unexpected character after '|'".to_string());
                    }
                }
                '(' => tokens.push(Token::LParen),
                ')' => tokens.push(Token::RParen),
                '$' => {
                    let mut identifier = String::new();
                    while let Some(next) = chars.peek() {
                        if next.is_alphanumeric() {
                            identifier.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token::Identifier(identifier));
                }
                _ if c.is_whitespace() => continue,
                _ => return Err(format!("Unexpected character: {c}")),
            }
        }
        Ok(tokens)
    }
}

fn evaluate_or(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let mut lhs = evaluate_and(stream, mapping, mem)?;
    while let Some(Token::Or) = stream.peek() {
        let rhs = evaluate_and(stream, mapping, mem)?;
        lhs = (lhs != 0 || rhs != 0) as u32;
    }
    Ok(lhs)
}

fn evaluate_and(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let mut lhs = evaluate_comp(stream, mapping, mem)?;
    while let Some(Token::And) = stream.peek() {
        let rhs = evaluate_comp(stream, mapping, mem)?;
        lhs = (lhs != 0 && rhs != 0) as u32;
    }
    Ok(lhs)
}

fn evaluate_comp(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let mut lhs = evaluate_term(stream, mapping, mem)?;
    loop {
        let op = match stream.peek() {
            Some(Token::EqualEqual) => stream.next().unwrap(),
            Some(Token::BangEqual) => stream.next().unwrap(),
            _ => break,
        };
        let rhs = evaluate_term(stream, mapping, mem)?;
        match op {
            Token::EqualEqual => {
                lhs = (lhs == rhs) as u32;
            }
            Token::BangEqual => {
                lhs = (lhs != rhs) as u32;
            }
            _ => break,
        }
    }
    Ok(lhs)
}

fn evaluate_term(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let mut lhs = evaluate_factor(stream, mapping, mem)?;
    loop {
        let op = match stream.peek() {
            Some(Token::Plus) => stream.next().unwrap(),
            Some(Token::Minus) => stream.next().unwrap(),
            _ => break,
        };
        let rhs = evaluate_factor(stream, mapping, mem)?;
        match op {
            Token::Plus => {
                lhs = lhs.wrapping_add(rhs);
            }
            Token::Minus => {
                lhs = lhs.wrapping_sub(rhs);
            }
            _ => break,
        }
    }
    Ok(lhs)
}

fn evaluate_factor(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let mut lhs = evaluate_unary(stream, mapping, mem)?;
    loop {
        let op = match stream.peek() {
            Some(Token::Star) => stream.next().unwrap(),
            Some(Token::Slash) => stream.next().unwrap(),
            _ => break,
        };
        let rhs = evaluate_unary(stream, mapping, mem)?;
        match op {
            Token::Star => {
                lhs = lhs.wrapping_mul(rhs);
            }
            Token::Slash => {
                if rhs == 0 {
                    return Err("Division by zero".to_string());
                }
                lhs = lhs.wrapping_div(rhs);
            }
            _ => break,
        }
    }
    Ok(lhs)
}

fn evaluate_unary(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    if let Some(Token::Minus) = stream.peek() {
        stream.next(); // consume the minus
        let value = evaluate_primary(stream, mapping, mem)?;
        Ok(value.wrapping_neg())
    } else if let Some(Token::Plus) = stream.peek() {
        stream.next(); // consume the plus
        evaluate_primary(stream, mapping, mem)
    } else if let Some(Token::Star) = stream.peek() {
        stream.next(); // consume the star
        let addr = evaluate_primary(stream, mapping, mem)?;
        Ok(mem.vread(addr, 4))
    } else {
        evaluate_primary(stream, mapping, mem)
    }
}

fn evaluate_primary(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    match stream.next() {
        Some(Token::Number(n)) => Ok(n),
        Some(Token::Identifier(ref id)) => mapping
            .get(id)
            .cloned()
            .ok_or_else(|| format!("Unknown identifier: {id}")),
        Some(Token::LParen) => {
            let value = evaluate_term(stream, mapping, mem)?;
            if stream.next() != Some(Token::RParen) {
                return Err("Mismatched parentheses".to_string());
            }
            Ok(value)
        }
        Some(o) => Err(format!("Unexpected token {o:?}")),
        None => Err("Unexpected end of expression".to_string()),
    }
}

pub fn evaluate_expr(
    expr: &str,
    mapping: &std::collections::HashMap<String, u32>,
    mem: &Memory,
) -> Result<u32, String> {
    let tokens = Token::tokenize(expr)?;
    let mut stream = tokens.into_iter().peekable();
    evaluate_or(&mut stream, mapping, mem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::Memory;

    fn eval_default(expr: &str) -> Result<u32, String> {
        let mapping = std::collections::HashMap::new();
        let mem = Memory::new(0, 1024);
        evaluate_expr(expr, &mapping, &mem)
    }

    fn eval_no_mem(
        expr: &str,
        mapping: &std::collections::HashMap<String, u32>,
    ) -> Result<u32, String> {
        evaluate_expr(expr, mapping, &Memory::new(0, 1024))
    }

    fn generate_random_expr(depth: usize) -> (u32, String) {
        if depth == 0 {
            let num: u32 = rand::random();
            return (num, num.to_string());
        }
        match rand::random_range(3..7) {
            0 => todo!("Generate a random or expr"),
            1 => todo!("Generate a random and expr"),
            2 => todo!("Generate a random comp expr"),
            3 => {
                let (lhs, lstr) = generate_random_expr(depth - 1);
                let (rhs, rstr) = generate_random_expr(depth - 1);
                let op = if rand::random_bool(0.5) { '+' } else { '-' };
                (
                    if op == '+' {
                        lhs.wrapping_add(rhs)
                    } else {
                        lhs.wrapping_sub(rhs)
                    },
                    format!("({lstr} {op} {rstr})"),
                )
            }
            4 => {
                let (lhs, lstr) = generate_random_expr(depth - 1);
                let (rhs, rstr) = loop {
                    let (rhs, rstr) = generate_random_expr(depth - 1);
                    if rhs != 0 {
                        break (rhs, rstr);
                    }
                };
                let op = if rand::random_bool(0.5) { '*' } else { '/' };
                (
                    if op == '*' {
                        lhs.wrapping_mul(rhs)
                    } else {
                        lhs.wrapping_div(rhs)
                    },
                    format!("({lstr} {op} {rstr})"),
                )
            }
            5 => {
                let (rhs, rstr) = generate_random_expr(depth - 1);
                let op = if rand::random_bool(0.5) { '-' } else { '+' };
                (
                    if op == '-' { rhs.wrapping_neg() } else { rhs },
                    format!("({op}{rstr})"),
                )
            }
            6 => {
                if rand::random_bool(0.75) {
                    let num: u32 = rand::random();
                    (num, num.to_string())
                } else {
                    let (val, expr) = generate_random_expr(depth - 1);
                    (val, format!("({expr})"))
                }
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn test_tokenize() {
        let input = "3 + 5 * (2 - 8)";
        let expected = vec![
            Token::Number(3),
            Token::Plus,
            Token::Number(5),
            Token::Star,
            Token::LParen,
            Token::Number(2),
            Token::Minus,
            Token::Number(8),
            Token::RParen,
        ];
        assert_eq!(Token::tokenize(input).unwrap(), expected);
    }

    #[test]
    fn test_evaluate_expr() {
        let expr = "3 + 5 * (2 - 8)";
        let result = eval_default(expr).unwrap();
        assert_eq!(result, (3 + 5 * (2_i32 - 8)) as u32);
    }

    #[test]
    fn test_evaluate_with_variables() {
        let mut mapping = std::collections::HashMap::new();
        mapping.insert("x".to_string(), 10);
        mapping.insert("y".to_string(), 20);
        let expr = "$x + -$y * 2";

        let tokens = Token::tokenize(expr).unwrap();
        let expected_tokens = vec![
            Token::Identifier("x".to_string()),
            Token::Plus,
            Token::Minus,
            Token::Identifier("y".to_string()),
            Token::Star,
            Token::Number(2),
        ];
        assert_eq!(tokens, expected_tokens);

        let result = eval_no_mem(expr, &mapping).unwrap();
        assert_eq!(result, (10 + -20 * 2) as u32);
    }

    #[test]
    fn test_evaluate_invalid_expr() {
        let expr = "3 + 5 * (2 - 8";
        let result = eval_default(expr);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Mismatched parentheses".to_string());
    }

    #[test]
    fn test_memory_access() {
        let mut mem = Memory::new(0, 1024);
        mem.vwrite(0x10, 4, 42);
        let mapping = std::collections::HashMap::new();
        let expr = "*0x10";

        let result = evaluate_expr(expr, &mapping, &mem).unwrap();
        assert_eq!(result, 42);
    }

    #[test]
    fn test_custom_expr() {
        let expr = "3358367570 / 2521309595 * 3752730769 - 2435995905";
        let res = eval_default(expr).unwrap();
        assert_eq!(res, 1316734864);
    }

    #[test]
    fn test_random_expr() {
        for i in 0..100 {
            let (expected_value, expr) = generate_random_expr(3);
            let result = eval_default(&expr).unwrap();
            assert_eq!(result, expected_value, "#{i} {expr}");
        }
    }
}
