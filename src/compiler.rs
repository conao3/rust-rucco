use std::rc::Rc;

use crate::types::{self, RuccoAtom, RuccoDataType, RuccoExp, RuccoRuntimeErr};

/// Compile a supported form to a list of SECD-style instructions.
pub fn compile(
    exp: &types::RuccoExpRef,
    arena: &mut types::RuccoArena,
) -> anyhow::Result<types::RuccoExpRef> {
    let stop = arena.alloc_symbol("stop");
    let code = types::alloc!(arena, [[stop]]);
    comp(exp, arena, &code)
}

fn push_constant(
    exp: &types::RuccoExpRef,
    arena: &mut types::RuccoArena,
    code: &types::RuccoExpRef,
) -> types::RuccoExpRef {
    let ldc = arena.alloc_symbol("ldc");
    types::alloc!(arena, [[ldc, exp]; code])
}

fn comp(
    exp: &types::RuccoExpRef,
    arena: &mut types::RuccoArena,
    code: &types::RuccoExpRef,
) -> anyhow::Result<types::RuccoExpRef> {
    let exp_ptr = exp.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?;
    let value = exp_ptr.borrow();
    match &*value {
        RuccoExp::Atom(RuccoAtom::Symbol(name)) if name != "t" && name != "nil" => {
            Err(RuccoRuntimeErr::VoidVariable { name: name.clone() }.into())
        }
        RuccoExp::Atom(_) => Ok(push_constant(exp, arena, code)),
        RuccoExp::Cons { car, cdr } => {
            let operator = car.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?;
            let args = cdr.upgrade().ok_or(RuccoRuntimeErr::InvalidReference)?;
            let operator = operator.borrow();
            let args = args.borrow();

            match &*operator {
                RuccoExp::Atom(RuccoAtom::Symbol(name)) if name == "quote" => {
                    let nil = arena.alloc_symbol("nil");
                    let [value] = args.extract_args::<1, 1>(name, &nil)?;
                    Ok(push_constant(&Rc::downgrade(&value), arena, code))
                }
                RuccoExp::Atom(RuccoAtom::Symbol(name)) if name == "if" => {
                    let nil = arena.alloc_symbol("nil");
                    let [test, then_branch, else_branch] = args.extract_args::<2, 3>(name, &nil)?;

                    let join = arena.alloc_symbol("join");
                    let join_code = types::alloc!(arena, [[join]]);
                    let then_code = comp(&Rc::downgrade(&then_branch), arena, &join_code)?;
                    let else_code = comp(&Rc::downgrade(&else_branch), arena, &join_code)?;

                    let sel = arena.alloc_symbol("sel");
                    let continuation = types::alloc!(arena, [[sel, then_code, else_code]; code]);
                    comp(&Rc::downgrade(&test), arena, &continuation)
                }
                RuccoExp::Atom(RuccoAtom::Symbol(name)) => {
                    Err(RuccoRuntimeErr::VoidFunction { name: name.clone() }.into())
                }
                _ => Err(RuccoRuntimeErr::WrongTypeArgument {
                    name: "operator".to_string(),
                    expected: RuccoDataType::Symbol,
                    actual: (&*operator).into(),
                }
                .into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core;

    fn compile_form(input: &str) -> anyhow::Result<String> {
        core::rep(
            input,
            &mut core::RuccoEnv::new(),
            &mut types::RuccoArena::default(),
        )
    }

    #[test]
    fn literals_and_quotes_compile_into_flat_instruction_lists() {
        for (input, expected) in [
            ("nil", "((ldc nil) (stop))"),
            ("t", "((ldc t) (stop))"),
            ("6", "((ldc 6) (stop))"),
            ("1.5", "((ldc 1.5) (stop))"),
            ("1.0", "((ldc 1.0) (stop))"),
            ("'()", "((ldc nil) (stop))"),
            ("'(a . b)", "((ldc (a . b)) (stop))"),
        ] {
            assert_eq!(compile_form(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn conditionals_use_flat_continuations_and_default_to_nil() {
        assert_eq!(
            compile_form("(if t 'yes)").unwrap(),
            "((ldc t) (sel ((ldc yes) (join)) ((ldc nil) (join))) (stop))"
        );
        assert_eq!(
            compile_form("(if (if nil t nil) 'yes 'no)").unwrap(),
            "((ldc nil) (sel ((ldc t) (join)) ((ldc nil) (join))) (sel ((ldc yes) (join)) ((ldc no) (join))) (stop))"
        );
    }

    #[test]
    fn special_forms_require_proper_argument_lists_and_exact_arity() {
        for (input, operator, actual) in [
            ("(quote)", "quote", 0),
            ("(quote a b)", "quote", 2),
            ("(if)", "if", 0),
            ("(if t)", "if", 1),
            ("(if t 1 2 3)", "if", 4),
        ] {
            let err = compile_form(input).unwrap_err();
            assert!(matches!(
                err.downcast_ref(),
                Some(RuccoRuntimeErr::WrongNumberOfArguments { name, actual: n, .. })
                    if name == operator && *n == actual
            ));
        }
        for input in ["(quote a . b)", "(if t 1 . 2)"] {
            let err = compile_form(input).unwrap_err();
            assert!(matches!(
                err.downcast_ref(),
                Some(RuccoRuntimeErr::WrongTypeArgument { .. })
            ));
        }
    }

    #[test]
    fn unsupported_forms_are_reported_without_panicking() {
        assert!(matches!(
            compile_form("unknown").unwrap_err().downcast_ref(),
            Some(RuccoRuntimeErr::VoidVariable { name }) if name == "unknown"
        ));
        assert!(matches!(
            compile_form("(unknown 1)").unwrap_err().downcast_ref(),
            Some(RuccoRuntimeErr::VoidFunction { name }) if name == "unknown"
        ));
        for input in ["(42)", "((quote a))"] {
            let err = compile_form(input).unwrap_err();
            assert!(
                matches!(err.downcast_ref(), Some(RuccoRuntimeErr::WrongTypeArgument { name, .. }) if name == "operator")
            );
        }
    }
}
