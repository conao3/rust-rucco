use super::RuccoExp;

#[derive(thiserror::Error, Debug)]
pub enum RuccoReplErr {
    #[error("No form to compile")]
    EmptyInput,
}

#[derive(thiserror::Error, Debug)]
pub enum RuccoReaderErr {
    #[error("Unexpected end of input")]
    UnexpectedEof,

    #[error("Unexpected character {char:?}")]
    UnexpectedChar { char: char },

    #[error("Expected one form, found trailing input")]
    TrailingInput,

    #[error("Numeric literal is out of range: {token}")]
    InvalidNumber { token: String },

    #[error("Forms may not nest more than {limit} levels deep")]
    NestingLimit { limit: usize },
}

#[derive(Debug)]
pub enum RuccoDataType {
    // top level
    Atom,
    Cons,

    // atom
    Int,
    Float,
    Symbol,

    // cons
    List,
    DotList,

    // bool
    Nil,
    T,
}

#[derive(Debug)]
pub struct RuccoActualDataType {
    pub data_type: Vec<RuccoDataType>,
    pub value: String,
}

impl From<&RuccoExp> for RuccoActualDataType {
    fn from(exp: &RuccoExp) -> Self {
        match exp {
            RuccoExp::Atom(atom) => match atom {
                super::RuccoAtom::Int(e) => RuccoActualDataType {
                    data_type: vec![RuccoDataType::Atom, RuccoDataType::Int],
                    value: e.to_string(),
                },
                super::RuccoAtom::Float(e) => RuccoActualDataType {
                    data_type: vec![RuccoDataType::Atom, RuccoDataType::Float],
                    value: e.to_string(),
                },
                super::RuccoAtom::Symbol(e) => RuccoActualDataType {
                    data_type: vec![RuccoDataType::Atom, RuccoDataType::Symbol],
                    value: e.to_string(),
                },
            },
            RuccoExp::Cons { car: _, cdr: _ } => RuccoActualDataType {
                data_type: vec![RuccoDataType::Cons, RuccoDataType::List],
                value: exp.to_string(),
            },
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum RuccoRuntimeErr {
    #[error("Undefined variable: {name}")]
    VoidVariable { name: String },

    #[error("Unsupported form: {name}")]
    VoidFunction { name: String },

    #[error("Invalid expression reference")]
    InvalidReference,

    #[error("{name}: expected {expected:?}, got {}", actual.value)]
    WrongTypeArgument {
        name: String,
        expected: RuccoDataType,
        actual: RuccoActualDataType,
    },

    #[error("{name}: wrong number of arguments (expected {expected:?}, got {actual})")]
    WrongNumberOfArguments {
        name: String,
        expected: (usize, usize),
        actual: usize,
    },

    #[error("Unreachable")]
    Unreachable,
}
