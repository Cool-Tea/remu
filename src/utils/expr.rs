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
                    let mut number = c.to_digit(10).unwrap();
                    while let Some(&next) = chars.peek() {
                        if next.is_ascii_digit() {
                            chars.next();
                            number = number * 10 + next.to_digit(10).unwrap();
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token::Number(number));
                }
                '+' => tokens.push(Token::Plus),
                '-' => tokens.push(Token::Minus),
                '*' => tokens.push(Token::Star),
                '/' => tokens.push(Token::Slash),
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

fn evaluate_term(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
) -> Result<u32, String> {
    let mut lhs = evaluate_factor(stream, mapping)?;
    loop {
        let op = match stream.peek() {
            Some(Token::Plus) => stream.next().unwrap(),
            Some(Token::Minus) => stream.next().unwrap(),
            _ => break,
        };
        let rhs = evaluate_factor(stream, mapping)?;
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
) -> Result<u32, String> {
    let mut lhs = evaluate_unary(stream, mapping)?;
    loop {
        let op = match stream.peek() {
            Some(Token::Star) => stream.next().unwrap(),
            Some(Token::Slash) => stream.next().unwrap(),
            _ => break,
        };
        let rhs = evaluate_unary(stream, mapping)?;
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
) -> Result<u32, String> {
    if let Some(Token::Minus) = stream.peek() {
        stream.next(); // consume the minus
        let value = evaluate_primary(stream, mapping)?;
        Ok(value.wrapping_neg())
    } else {
        evaluate_primary(stream, mapping)
    }
}

fn evaluate_primary(
    stream: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    mapping: &std::collections::HashMap<String, u32>,
) -> Result<u32, String> {
    match stream.next() {
        Some(Token::Number(n)) => Ok(n),
        Some(Token::Identifier(ref id)) => mapping
            .get(id)
            .cloned()
            .ok_or_else(|| format!("Unknown identifier: {id}")),
        Some(Token::LParen) => {
            let value = evaluate_term(stream, mapping)?;
            if stream.next() != Some(Token::RParen) {
                return Err("Mismatched parentheses".to_string());
            }
            Ok(value)
        }
        Some(o) => Err(format!("Unexpected token {o:?}")),
        None => Err("Unexpected end of expression".to_string()),
    }
}

pub fn evaluate_with_variables(
    expr: &str,
    mapping: &std::collections::HashMap<String, u32>,
) -> Result<u32, String> {
    let tokens = Token::tokenize(expr)?;
    let mut stream = tokens.into_iter().peekable();
    evaluate_term(&mut stream, mapping)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mapping = std::collections::HashMap::new();
        let expr = "3 + 5 * (2 - 8)";
        let result = evaluate_with_variables(expr, &mapping).unwrap();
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

        let result = evaluate_with_variables(expr, &mapping).unwrap();
        assert_eq!(result, (10 + -20 * 2) as u32);
    }
}
