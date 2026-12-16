#[derive(Debug, PartialEq)]
pub enum RuccoAtom {
    Int(i64),
    Float(f64),
    Symbol(String),
}

impl Eq for RuccoAtom {}

impl std::fmt::Display for RuccoAtom {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            RuccoAtom::Int(e) => write!(f, "{}", e),
            // Preserve the distinction between integral floats and integer literals.
            RuccoAtom::Float(e) if e.fract() == 0.0 => write!(f, "{e:.1}"),
            RuccoAtom::Float(e) => write!(f, "{e}"),
            RuccoAtom::Symbol(e) => write!(f, "{}", e),
        }
    }
}

impl std::convert::From<i64> for RuccoAtom {
    fn from(e: i64) -> Self {
        RuccoAtom::Int(e)
    }
}

impl std::convert::From<f64> for RuccoAtom {
    fn from(e: f64) -> Self {
        RuccoAtom::Float(e)
    }
}

impl RuccoAtom {
    pub fn new_symbol<T>(e: T) -> Self
    where
        T: Into<String>,
    {
        RuccoAtom::Symbol(e.into())
    }
}
