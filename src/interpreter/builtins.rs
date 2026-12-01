use super::*;

pub fn preload_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    program: &[Stmt<'ast>],
) -> Result<(), Diagnostic> {
    // std::cmp::Ord
}
