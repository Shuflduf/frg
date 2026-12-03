use super::*;

mod import;

pub fn preload_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    program: &[Stmt<'ast>],
) -> Result<(), Diagnostic> {
    // std::cmp::Ord
    Ok(())
}

pub fn load_import<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    path: &Path,
    dir: &Path,
    span: SimpleSpan,
) -> Result<Value<'ast>, Diagnostic> {
    // Err(dia)
    todo!()
}
