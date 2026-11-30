use super::*;

fn resolve<'ast>(
    state: &mut State<'ast>,
    path: &[Expr<'ast>],
) -> Result<Variable<'ast>, Diagnostic> {
    Err(Diagnostic::new("fuck"))
}
