use chumsky::{
    Parser,
    input::Input,
    span::{SimpleSpan, Spanned},
};
use std::fs;

use crate::{interpreter::builtins::import::visit_block_imports, lexer, parser};

use super::*;

mod import;

pub fn preload_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    program: &[Stmt<'ast>],
) -> Result<(), Diagnostic> {
    visit_block_imports(imports, dir, program)?;
    Ok(())
}

pub fn load_import<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    path: &Path,
    dir: &Path,
    span: SimpleSpan,
) -> Result<Value<'ast>, Diagnostic> {
    let canonical = resolve_import_path(path, dir);
    {
        let ctx = imports.borrow();
        if let Some(slot) = ctx.modules.get(&canonical) {
            return Ok(slot.borrow().value.clone());
        }
        if let Some(slot) = ctx.loading.get(&canonical) {
            return Ok(Value::Reference(Rc::clone(slot)));
        }
    }

    let placeholder = Rc::new(RefCell::new(Slot {
        vtype_name: Spanned {
            inner: "module",
            span,
        },
        vtype: TypeValue::Primitive(VarType::Module),
        value: Value::Module(HashMap::new()),
        constant: false,
        private: false,
    }));
    imports
        .borrow_mut()
        .loading
        .insert(canonical.clone(), Rc::clone(&placeholder));

    let result = || -> Result<Value<'ast>, Diagnostic> {
        let prefix = format!("in `{}`", canonical.display());
        let src = fs::read_to_string(&canonical).map_err(|error| {
            Diagnostic::new(format!("cannot read `{}`: {error}", canonical.display()))
        })?;
        let src: &'ast str = Box::leak(src.into_boxed_str());
        let filename = canonical.to_string_lossy().into_owned();
        let in_imported = |diag: Diagnostic| diag.with_source(src, &filename).with_prefix(&prefix);
        let ast = create_ast(src).map_err(in_imported)?;
        let imported_dir = canonical
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        preload_imports(imports, &imported_dir, &ast).map_err(in_imported)?;
        let mut state = State::new(Rc::clone(imports), imported_dir);
        exec_statements(&mut state, &ast).map_err(in_imported)?;
        let scope = state.scopes.into_iter().next().unwrap_or_default();
        let module = public_module(scope);
        placeholder.borrow_mut().value = module.clone();
        Ok(module)
    }();
    let mut ctx = imports.borrow_mut();
    ctx.loading.remove(&canonical);
    if result.is_ok() {
        ctx.modules.insert(canonical, placeholder);
    }
    result
}

fn public_module<'ast>(scope: Scope<'ast>) -> Value<'ast> {
    Value::Module(
        scope
            .variables
            .into_iter()
            .filter(|(_, variable)| !variable.is_private())
            .collect(),
    )
}

fn create_ast<'ast>(src: &'ast str) -> Result<Vec<Stmt<'ast>>, Diagnostic> {
    let tokens = lexer::lex(src)?;
    // let delimiter_check = check_delimiters(&tokens);
    let parse_tokens = Box::leak(tokens.clone().into_boxed_slice());
    let eoi = SimpleSpan::from(src.len()..src.len());
    let parser = parser::create_parser(src);
    let ast = parser
        .parse(parse_tokens.split_spanned(eoi))
        .into_result()
        .map_err(|errors| match errors.first() {
            Some(error) => Diagnostic::from_parse_error(error, &tokens, src),
            None => Diagnostic::basic("failed to parse module", eoi),
        })?;
    Ok(ast)
}

fn resolve_import_path(path: &Path, dir: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        dir.join(path)
    };
    joined.canonicalize().unwrap_or(joined)
}
