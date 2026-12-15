//! Operator codes of `<operator-name>` and `<expression>`.

pub(crate) fn operator_symbol(first: u8, second: u8) -> Option<&'static str> {
    Some(match [first, second] {
        [b'n', b'w'] => " new",
        [b'n', b'a'] => " new[]",
        [b'd', b'l'] => " delete",
        [b'd', b'a'] => " delete[]",
        [b'p', b's'] => "+",
        [b'n', b'g'] => "-",
        [b'a', b'd'] => "&",
        [b'd', b'e'] => "*",
        [b'c', b'o'] => "~",
        [b'p', b'l'] => "+",
        [b'm', b'i'] => "-",
        [b'm', b'l'] => "*",
        [b'd', b'v'] => "/",
        [b'r', b'm'] => "%",
        [b'a', b'n'] => "&",
        [b'o', b'r'] => "|",
        [b'e', b'o'] => "^",
        [b'a', b'S'] => "=",
        [b'p', b'L'] => "+=",
        [b'm', b'I'] => "-=",
        [b'm', b'L'] => "*=",
        [b'd', b'V'] => "/=",
        [b'r', b'M'] => "%=",
        [b'a', b'N'] => "&=",
        [b'o', b'R'] => "|=",
        [b'e', b'O'] => "^=",
        [b'l', b's'] => "<<",
        [b'r', b's'] => ">>",
        [b'l', b'S'] => "<<=",
        [b'r', b'S'] => ">>=",
        [b'e', b'q'] => "==",
        [b'n', b'e'] => "!=",
        [b'l', b't'] => "<",
        [b'g', b't'] => ">",
        [b'l', b'e'] => "<=",
        [b'g', b'e'] => ">=",
        [b'n', b't'] => "!",
        [b'a', b'a'] => "&&",
        [b'o', b'o'] => "||",
        [b'p', b'p'] => "++",
        [b'm', b'm'] => "--",
        [b'c', b'm'] => ",",
        [b'p', b'm'] => "->*",
        [b'p', b't'] => "->",
        [b'c', b'l'] => "()",
        [b'i', b'x'] => "[]",
        [b'q', b'u'] => "?:",
        [b's', b's'] => "<=>",
        _ => return None,
    })
}

pub(crate) fn operator_arity(first: u8, second: u8) -> Option<u8> {
    Some(match [first, second] {
        [b'q', b'u'] => 3,
        [b'p', b's']
        | [b'n', b'g']
        | [b'a', b'd']
        | [b'd', b'e']
        | [b'c', b'o']
        | [b'n', b't']
        | [b'p', b'p']
        | [b'm', b'm']
        | [b'd', b'l']
        | [b'd', b'a'] => 1,
        _ if operator_symbol(first, second).is_some() => 2,
        _ => return None,
    })
}

/// Expression forms that are not a plain unary or binary operator.
pub(crate) fn expression_special(first: u8, second: u8) -> bool {
    matches!(
        [first, second],
        [b'c', b'l']
            | [b'c', b'v']
            | [b't', b'l']
            | [b'i', b'l']
            | [b'd', b'c']
            | [b's', b'c']
            | [b'c', b'c']
            | [b'r', b'c']
            | [b't', b'i']
            | [b't', b'e']
            | [b's', b't']
            | [b's', b'z']
            | [b'a', b't']
            | [b'a', b'z']
            | [b'n', b'x']
            | [b's', b'o']
            | [b'd', b't']
            | [b'p', b't']
            | [b'd', b's']
            | [b's', b'Z']
            | [b's', b'P']
            | [b's', b'p']
            | [b't', b'w']
            | [b't', b'r']
            | [b'g', b's']
            | [b'n', b'w']
            | [b'n', b'a']
            | [b'd', b'l']
            | [b'd', b'a']
    )
}
