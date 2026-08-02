#[derive(Debug, PartialEq)]
pub enum MatrixError {
    /// When you try to add/multiply matrices of incompatible shapes
    DimensionMismatch,
    /// When an operation strictly requires a square matrix (like Eigenvalues)
    NotSquare,
    /// When a matrix has a determinant of 0 and cannot be inverted or decomposed cleanly
    SingularMatrix,
    /// Any mathematically invalid state (like dividing by zero lengths in QR)
    ZeroLengthVector,
}

impl std::fmt::Display for MatrixError {
    fn fmt (&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MatrixError::DimensionMismatch => writeln!(f, "Matrix dimensions do not match for this operation."),
            MatrixError::NotSquare => writeln!(f, "Operation requires a square matrix."),
            MatrixError::SingularMatrix => writeln!(f, "Matrix is singular (determinant is 0) and cannot be inverted/solved."),
            MatrixError::ZeroLengthVector => writeln!(f, "Encountered a vector with zero length during decomposition."),
        }
    }
}

impl std::error::Error for MatrixError {}
