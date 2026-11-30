use super::*;

enum Container<'ast> {
    Module(HashMap<String, Variable<'ast>>),
    Struct(HashMap<String, Variable<'ast>>),
}

impl<'ast> Container<'ast> {
    fn from_value(value: Value<'ast>, span: SimpleSpan) -> Result<Self, Diagnostic> {
        match value {
            Value::Module(members) => Ok(Self::Module(members)),
            Value::Struct(fields) => Ok(Self::Struct(fields)),
            other => Err(Diagnostic::basic(
                format!("cannot import from `{}`", other.type_name()),
                span,
            )),
        }
    }

    fn get(&self, name: &str) -> Option<&Variable<'ast>> {
        match self {
            Self::Module(members) | Self::Struct(members) => members.get(name),
        }
    }

    fn into_members(self) -> HashMap<String, Variable<'ast>> {
        match self {
            Self::Module(members) | Self::Struct(members) => members,
        }
    }

    fn member_kind(&self) -> &'static str {
        match self {
            Self::Module(_) => "member",
            Self::Struct(_) => "field",
        }
    }
}

pub fn eval<'ast>(
    state: &mut State<'ast>,
    expr: &Expr<'ast>,
    wildcard: bool,
) -> Result<(), Diagnostic> {
    if wildcard {
        let value = super::eval(state, expr)?;
        let container = Container::from_value(deref_shared(value, expr.span)?, expr.span)?;
        for (name, variable) in container.into_members() {
            if !variable.is_private() {
                state.declare(&name, variable.share());
            }
        }
        return Ok(());
    }
    let Expression::MemberAccess { parent, member } = &expr.inner else {
        return Err(Diagnostic::basic(
            "use statement requires a member access or wildcard",
            expr.span,
        ));
    };

    let value = super::eval(state, parent)?;
    let container = Container::from_value(deref_shared(value, parent.span)?, parent.span)?;
    let variable = container
        .get(member.inner)
        .ok_or_else(|| {
            Diagnostic::basic(
                format!("no {} `{}`", container.member_kind(), member.inner),
                member.span,
            )
        })?
        .share();

    state.declare(member.inner, variable);
    Ok(())
}

fn deref_shared<'ast>(mut value: Value<'ast>, span: SimpleSpan) -> Result<Value<'ast>, Diagnostic> {
    for _ in 0..64 {
        match value {
            Value::Reference(slot) => value = slot.borrow().value.share(),
            other => return Ok(other),
        }
    }

    Err(Diagnostic::basic(
        "reference chain is too deep (max 64)",
        span,
    ))
}
