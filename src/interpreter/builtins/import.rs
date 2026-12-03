use super::*;

pub fn visit_block_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    body: &[Stmt<'ast>],
) -> Result<(), Diagnostic> {
    for stmt in body {
        visit_stmt_imports(imports, dir, stmt)?;
    }
    Ok(())
}

fn visit_expr_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    expr: &Expr<'ast>,
) -> Result<(), Diagnostic> {
    match &expr.inner {
        Expression::Identifier(_) | Expression::Literal(_) => {}
        Expression::TypeLiteral(vtype) => visit_vtype_imports(imports, dir, vtype)?,
        Expression::BinaryOperation { left, right, .. } => {
            visit_expr_imports(imports, dir, left)?;
            visit_expr_imports(imports, dir, right)?;
        }
        Expression::UnaryOperation { right, .. } => visit_expr_imports(imports, dir, right)?,
        Expression::IndexAccess { parent, index } => {
            visit_expr_imports(imports, dir, parent)?;
            visit_expr_imports(imports, dir, index)?;
        }
        Expression::MemberAccess { parent, .. } => visit_expr_imports(imports, dir, parent)?,
        Expression::FunctionLiteral { body, .. } => visit_block_imports(imports, dir, body)?,
        Expression::FunctionCall { function, params } => {
            visit_expr_imports(imports, dir, function)?;
            for param in params {
                visit_expr_imports(imports, dir, param)?;
            }
        }
        Expression::VecLiteral(values) => {
            for value in values {
                visit_expr_imports(imports, dir, value)?;
            }
        }
        Expression::StructTypeDeclaration { fields } => {
            for (vtype, _, _) in fields {
                visit_vtype_imports(imports, dir, vtype)?;
            }
        }
        Expression::StructLiteral { parent, fields } => {
            visit_expr_imports(imports, dir, parent)?;
            for (_, value) in fields {
                visit_expr_imports(imports, dir, value)?;
            }
        }
        Expression::BuiltinCall { name, params } => match *name {
            "import" => {
                if let [path] = params.as_slice()
                    && let Expression::Literal(Literal::Str(path)) = &path.inner
                {
                    load_import(imports, Path::new(path), dir, expr.span)?;
                }
                for param in params {
                    visit_expr_imports(imports, dir, param)?;
                }
            }
            _ => todo!("{name}"),
        },
        Expression::ModuleLiteral(body) => visit_block_imports(imports, dir, body)?,
        _ => todo!("{expr:?}"),
    }
    Ok(())
}

fn visit_stmt_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    stmt: &Stmt<'ast>,
) -> Result<(), Diagnostic> {
    match &stmt.inner {
        Statement::Use { .. } => {}
        Statement::VariableDeclaration { vtype, value, .. } => {
            visit_vtype_imports(imports, dir, &vtype)?;
            if let Some(value) = value {
                visit_expr_imports(imports, dir, value)?;
            }
        }
        Statement::If {
            condition,
            body,
            else_ifs,
            else_body,
        } => {
            visit_expr_imports(imports, dir, condition)?;
            visit_block_imports(imports, dir, body)?;
            for (condition, body) in else_ifs {
                visit_expr_imports(imports, dir, condition)?;
                visit_block_imports(imports, dir, body)?;
            }
            visit_block_imports(imports, dir, else_body)?;
        }
        Statement::VariableAssignment { variable, expr, .. } => {
            visit_expr_imports(imports, dir, variable)?;
            visit_expr_imports(imports, dir, expr)?;
        }
        Statement::Return(expr) => {
            if let Some(expr) = expr {
                visit_expr_imports(imports, dir, expr)?;
            }
        }
        Statement::StandaloneExpression(expr) => visit_expr_imports(imports, dir, expr)?,
        Statement::Block(body) => visit_block_imports(imports, dir, body)?,
        Statement::Void(expr) => visit_expr_imports(imports, dir, expr)?,
    }
    Ok(())
}

fn visit_vtype_imports<'ast>(
    imports: &Rc<RefCell<ImportContext<'ast>>>,
    dir: &Path,
    vtype: &VarType<'ast>,
) -> Result<(), Diagnostic> {
    if let VarType::Custom(expr) = vtype {
        visit_expr_imports(imports, dir, expr)?;
    }
    Ok(())
}
