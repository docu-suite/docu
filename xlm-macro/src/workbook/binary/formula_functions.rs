use crate::error::{Result, XlmError};
use crate::function_inventory::{FTAB_LEN, formula_function_argc, formula_function_name};

use super::formula_support::{ensure, read_u16, stack_error};

pub(super) fn parse_function_call(
    ptg: u8,
    rgce: &mut &[u8],
    formula: &mut String,
    stack: &mut Vec<usize>,
) -> Result<()> {
    let (iftab, argc) = match ptg {
        0x22 | 0x42 | 0x62 => {
            ensure(rgce, 3, "PtgFuncVar")?;
            // MS-XLS 2.5.198.75 `PtgFuncVar`: `cparams` stores the argument
            // count in bits 0-6 and the `fCeFunc` command-table selector in
            // bit 7. Older parser code treated `0x8c` as 140 arguments instead
            // of 12, which turned valid command formulas into stack errors.
            let cparams = rgce[0];
            let raw_iftab = read_u16(&rgce[1..]) as usize;
            let mut argc = usize::from(cparams & 0x7F);
            let raw_iftab = if cparams & 0x80 != 0 {
                raw_iftab | 0x8000
            } else {
                raw_iftab
            };
            if raw_iftab >= FTAB_LEN
                && formula_function_name(raw_iftab) == Some("CALL")
                && stack.len() > argc
            {
                // special case: some formulas under-count a flag-bearing CALL
                // token so a prepared padding operand becomes the first argument.
                // sha256: b2575ba3b300cd52dd323f3c66b8a39958d4d686abaa3997f9e80cead8e30af5
                argc += 1;
            }
            *rgce = &rgce[3..];
            (raw_iftab, argc)
        }
        _ => {
            ensure(rgce, 2, "PtgFunc")?;
            let raw_iftab = read_u16(rgce) as usize;
            let argc = formula_function_argc(raw_iftab).ok_or_else(|| {
                XlmError::InvalidInput(format!(
                    "unsupported formula function index 0x{raw_iftab:X}"
                ))
            })?;
            *rgce = &rgce[2..];
            (raw_iftab, argc)
        }
    };
    let name = formula_function_name(iftab).ok_or_else(|| {
        if iftab & 0x8000 != 0 {
            XlmError::InvalidInput(format!(
                "unsupported CETAB command index 0x{:X}",
                iftab & 0x7FFF
            ))
        } else {
            XlmError::InvalidInput(format!("unsupported formula function index 0x{iftab:X}"))
        }
    })?;
    if stack.len() < argc {
        return Err(stack_error());
    }
    if argc == 0 {
        stack.push(formula.len());
        formula.push_str(name);
        formula.push_str("()");
        return Ok(());
    }

    let args_start = stack.len() - argc;
    let mut args = stack.split_off(args_start);
    let start = args[0];
    for item in &mut args {
        *item -= start;
    }
    let fargs = formula.split_off(start);
    stack.push(formula.len());
    args.push(fargs.len());
    let user_function_name = &fargs[args[0]..args[1]];
    if name == "User" && is_callable_user_function_name(user_function_name) {
        // MS-XLS 2.5.198.75 `PtgFuncVar`: for the user-defined function
        // sentinel, the first operand can be a future-function name or a
        // registered DLL alias. Malware often uses names such as
        // `_xlfn.CEILING.PRECISE` as inert padding, and real aliases such as
        // `Fider` must remain callable so REGISTER(...) can resolve them.
        // Other `User(...)` helpers are left intact because their first
        // operand can be a macro cell or side-effect formula that must not be
        // invoked as a function name.
        formula.push_str(user_function_name);
        formula.push('(');
        for window in args[1..].windows(2) {
            formula.push_str(&fargs[window[0]..window[1]]);
            formula.push(',');
        }
        if argc > 1 {
            formula.pop();
        }
        formula.push(')');
        return Ok(());
    }
    formula.push_str(name);
    formula.push('(');
    for window in args.windows(2) {
        formula.push_str(&fargs[window[0]..window[1]]);
        formula.push(',');
    }
    formula.pop();
    formula.push(')');
    Ok(())
}

fn is_future_function_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("_xlfn.") || lower.starts_with("_xlws.")
}

fn is_callable_user_function_name(name: &str) -> bool {
    is_future_function_name(name)
        || (!name.is_empty()
            && name
                .chars()
                .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '.'))
            && name
                .chars()
                .next()
                .is_some_and(|ch| ch.is_alphabetic() || ch == '_'))
}

#[cfg(test)]
mod tests {
    use super::is_callable_user_function_name;

    #[test]
    fn user_function_name_predicate_accepts_registered_aliases_only_when_safe() {
        assert!(is_callable_user_function_name("Fider"));
        assert!(is_callable_user_function_name("_xlfn.CEILING.PRECISE"));
        assert!(is_callable_user_function_name("СЛУЧМЕЖДУ"));
        assert!(!is_callable_user_function_name("$BG$16"));
        assert!(!is_callable_user_function_name("SET.NAME(foo)"));
        assert!(!is_callable_user_function_name("not a function"));
        assert!(!is_callable_user_function_name("-712638463"));
    }
}
