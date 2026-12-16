use crate::types::{self, RuccoReaderErr};

const MAX_NESTING_DEPTH: usize = 128;

pub struct Reader<'a> {
    input: &'a str,
    arena: &'a mut types::RuccoArena,
}

fn is_delimiter(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | '\'' | ';')
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl<'a> Reader<'a> {
    pub fn new(input: &'a str, arena: &'a mut types::RuccoArena) -> Self {
        Self { input, arena }
    }

    fn skip_trivia(&mut self) {
        loop {
            self.input = self.input.trim_start();
            let Some(comment) = self.input.strip_prefix(';') else {
                return;
            };
            self.input = &comment[comment.find(['\r', '\n']).unwrap_or(comment.len())..];
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.chars().next()
    }

    fn at_dot(&self) -> bool {
        self.input
            .strip_prefix('.')
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(is_delimiter))
    }

    fn read_atom(&mut self) -> anyhow::Result<types::RuccoExpRef> {
        let end = self.input.find(is_delimiter).unwrap_or(self.input.len());
        let (token, rest) = self.input.split_at(end);
        self.input = rest;

        let digits = token.strip_prefix(['+', '-']).unwrap_or(token);
        let invalid_number = || RuccoReaderErr::InvalidNumber {
            token: token.to_string(),
        };

        if is_digits(digits) {
            let n = token.parse::<i64>().map_err(|_| invalid_number())?;
            return Ok(self.arena.alloc(n.into()));
        }
        if digits.split_once('.').is_some_and(|(whole, fraction)| {
            (whole.is_empty() || is_digits(whole)) && is_digits(fraction)
        }) {
            let n = token.parse::<f64>().map_err(|_| invalid_number())?;
            if !n.is_finite() {
                return Err(invalid_number().into());
            }
            return Ok(self.arena.alloc(n.into()));
        }

        Ok(self.arena.alloc_symbol(token))
    }

    fn read_cons(&mut self, depth: usize) -> anyhow::Result<types::RuccoExpRef> {
        self.input = &self.input[1..]; // Skip '('.
        let mut head = Vec::new();

        let mut tail = loop {
            self.skip_trivia();
            match self.peek() {
                None => return Err(RuccoReaderErr::UnexpectedEof.into()),
                Some(')') => {
                    self.input = &self.input[1..];
                    break self.arena.alloc_symbol("nil");
                }
                Some('.') if self.at_dot() => {
                    if head.is_empty() {
                        return Err(RuccoReaderErr::UnexpectedChar { char: '.' }.into());
                    }
                    self.input = &self.input[1..];
                    let tail = self.read_at_depth(depth + 1)?;
                    self.skip_trivia();
                    match self.peek() {
                        Some(')') => {
                            self.input = &self.input[1..];
                            break tail;
                        }
                        Some(char) => return Err(RuccoReaderErr::UnexpectedChar { char }.into()),
                        None => return Err(RuccoReaderErr::UnexpectedEof.into()),
                    }
                }
                Some(_) => head.push(self.read_at_depth(depth + 1)?),
            }
        };

        for car in head.into_iter().rev() {
            tail = self.arena.alloc((car, tail).into());
        }
        Ok(tail)
    }

    /// Read one form, leaving any subsequent forms available for the next call.
    pub fn read(&mut self) -> anyhow::Result<types::RuccoExpRef> {
        self.read_at_depth(0)
    }

    pub(crate) fn read_complete(&mut self) -> anyhow::Result<types::RuccoExpRef> {
        self.skip_trivia();
        if self.input.is_empty() {
            return Err(types::RuccoReplErr::EmptyInput.into());
        }
        let exp = self.read()?;
        self.skip_trivia();
        if self.peek() == Some(')') {
            return Err(RuccoReaderErr::UnexpectedChar { char: ')' }.into());
        }
        if !self.input.is_empty() {
            return Err(RuccoReaderErr::TrailingInput.into());
        }
        Ok(exp)
    }

    fn read_at_depth(&mut self, depth: usize) -> anyhow::Result<types::RuccoExpRef> {
        if depth > MAX_NESTING_DEPTH {
            return Err(RuccoReaderErr::NestingLimit {
                limit: MAX_NESTING_DEPTH,
            }
            .into());
        }
        self.skip_trivia();

        match self.peek() {
            None => Err(RuccoReaderErr::UnexpectedEof.into()),
            Some('\'') => {
                self.input = &self.input[1..];
                let quote = self.arena.alloc_symbol("quote");
                let exp = self.read_at_depth(depth + 1)?;
                Ok(types::alloc!(self.arena, [quote, exp]))
            }
            Some('(') => self.read_cons(depth),
            Some(')') => Err(RuccoReaderErr::UnexpectedChar { char: ')' }.into()),
            Some('.') if self.at_dot() => Err(RuccoReaderErr::UnexpectedChar { char: '.' }.into()),
            Some(_) => self.read_atom(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use types::RuccoExp;
    use types::RuccoReaderErr;

    #[test]
    fn test_read_atom_0() {
        let input = "";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuccoReaderErr::UnexpectedEof.to_string());
    }

    #[test]
    fn test_read_atom_1() {
        let input = "    ";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuccoReaderErr::UnexpectedEof.to_string());
    }

    #[test]
    fn test_read_atom_2() {
        let input = "42";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), 42.into());
    }

    #[test]
    fn test_read_atom_3() {
        let input = "42.3";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap();
        let exp_ptr = exp.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), 42.3.into());
    }

    #[test]
    fn test_read_atom_4() {
        let input = "   42.3";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap();
        let exp_ptr = exp.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), 42.3.into());
    }

    #[test]
    fn test_read_atom_5() {
        let input = "a";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), RuccoExp::new_symbol("a"));
    }

    #[test]
    fn test_read_atom_6() {
        let input = "   a";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), RuccoExp::new_symbol("a"));
    }

    #[test]
    fn test_read_atom_7() {
        let input = "1+";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow(), RuccoExp::new_symbol("1+"));
    }

    #[test]
    fn test_read_cons_1() {
        let input = "(1 2 3)";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow().to_string(), "(1 2 3)".to_string());
    }

    #[test]
    fn test_read_cons_2() {
        let input = "(1 2 . 3)";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow().to_string(), "(1 2 . 3)".to_string());
    }

    #[test]
    fn test_read_cons_3() {
        let input = "(1 2 3";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuccoReaderErr::UnexpectedEof.to_string());
    }

    #[test]
    fn test_read_cons_4() {
        let input = "(1 2 . 3";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuccoReaderErr::UnexpectedEof.to_string());
    }

    #[test]
    fn test_read_cons_5() {
        let input = "(1 2 3))";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow().to_string(), "(1 2 3)".to_string());
    }

    #[test]
    fn test_read_cons_6() {
        let input = "(1 2 . 3))";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow().to_string(), "(1 2 . 3)".to_string());
    }

    #[test]
    fn test_read_quote() {
        let input = "'a";
        let arena = &mut types::RuccoArena::default();
        let mut reader = Reader::new(input, arena);
        let exp_ = reader.read().unwrap();
        let exp_ptr = exp_.upgrade().unwrap();
        assert_eq!(*exp_ptr.borrow().to_string(), "(quote a)".to_string());
    }

    fn read_print(input: &str) -> String {
        let mut arena = types::RuccoArena::default();
        let form = Reader::new(input, &mut arena).read_complete().unwrap();
        form.upgrade().unwrap().borrow().to_string()
    }

    #[test]
    fn whitespace_comments_and_unicode_are_delimited_consistently() {
        assert_eq!(
            read_print("; ignored )\n(1\t2\r\n α\u{2003}β; ignored (\r3)"),
            "(1 2 α β 3)"
        );
        assert_eq!(
            read_print("'; comment after quote\nélan ; trailing comment"),
            "(quote élan)"
        );
        assert_eq!(
            read_print("(1; tail on next line\n . ; comment\n 2)"),
            "(1 . 2)"
        );
    }

    #[test]
    fn standalone_dot_does_not_capture_decimal_numbers_or_symbol_prefixes() {
        assert_eq!(
            read_print("(1 .5 -.25 +.125 .name 1.0)"),
            "(1 0.5 -0.25 0.125 .name 1.0)"
        );
        assert_eq!(read_print("(1 .(2 3))"), "(1 2 3)");
        assert_eq!(read_print("(1 . nil)"), "(1)");
        assert_eq!(read_print("()"), "nil");
    }

    #[test]
    fn malformed_lists_and_extra_input_are_distinguished_from_incomplete_forms() {
        let mut arena = types::RuccoArena::default();
        for (input, unexpected) in [
            (")", ')'),
            (".", '.'),
            ("(. 1)", '.'),
            ("(a .)", ')'),
            ("(a . b c)", 'c'),
            ("(a))", ')'),
        ] {
            let err = Reader::new(input, &mut arena).read_complete().unwrap_err();
            assert!(
                matches!(err.downcast_ref(), Some(RuccoReaderErr::UnexpectedChar { char }) if *char == unexpected),
                "{input}: {err}"
            );
        }
        for input in ["(", "'", "(1 . ; waiting for a tail"] {
            let err = Reader::new(input, &mut arena).read_complete().unwrap_err();
            assert!(
                matches!(err.downcast_ref(), Some(RuccoReaderErr::UnexpectedEof)),
                "{input}: {err}"
            );
        }
        let err = Reader::new("1 two", &mut arena)
            .read_complete()
            .unwrap_err();
        assert!(matches!(
            err.downcast_ref(),
            Some(RuccoReaderErr::TrailingInput)
        ));
        let err = Reader::new("\t; nothing to compile", &mut arena)
            .read_complete()
            .unwrap_err();
        assert!(err.is::<types::RuccoReplErr>());
    }

    #[test]
    fn numeric_literals_handle_integer_bounds_and_report_overflow() {
        assert_eq!(read_print("-9223372036854775808"), "-9223372036854775808");
        assert_eq!(read_print("+9223372036854775807"), "9223372036854775807");
        let mut arena = types::RuccoArena::default();
        for input in [
            "9223372036854775808".to_string(),
            format!("{}.5", "9".repeat(310)),
        ] {
            let err = Reader::new(&input, &mut arena).read().unwrap_err();
            assert!(
                matches!(err.downcast_ref(), Some(RuccoReaderErr::InvalidNumber { token }) if *token == input)
            );
        }
    }

    #[test]
    fn nested_forms_beyond_the_reader_limit_return_an_error() {
        let input = format!("{}1", "'".repeat(MAX_NESTING_DEPTH + 1));
        let mut arena = types::RuccoArena::default();
        let err = Reader::new(&input, &mut arena).read().unwrap_err();
        assert!(
            matches!(err.downcast_ref(), Some(RuccoReaderErr::NestingLimit { limit }) if *limit == MAX_NESTING_DEPTH)
        );
    }

    #[test]
    fn read_still_supports_consuming_one_form_at_a_time() {
        let mut arena = types::RuccoArena::default();
        let mut reader = Reader::new("1; comment\n'foo", &mut arena);
        let first = reader.read().unwrap();
        let second = reader.read().unwrap();
        assert_eq!(first.upgrade().unwrap().borrow().to_string(), "1");
        assert_eq!(
            second.upgrade().unwrap().borrow().to_string(),
            "(quote foo)"
        );
        assert!(matches!(
            reader.read().unwrap_err().downcast_ref(),
            Some(RuccoReaderErr::UnexpectedEof)
        ));
    }
}
