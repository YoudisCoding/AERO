use aero_diagnostics::Span;

#[derive(Debug, Clone)]
pub struct Program {
    pub file: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub enum Item {
    Function(FunctionDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    TypeAlias(TypeAliasDecl),
    ModuleConnect(ModuleConnectDecl),
    Use(UseDecl),
    TopLevelStmt(Stmt),
}

#[derive(Debug, Clone)]
pub struct TypeAliasDecl {
    pub is_export: bool,
    pub name: String,
    pub target: TypeExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: TypeExpr,
    pub default: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FunctionDecl {
    pub is_export: bool,
    pub is_extern: bool,
    pub is_kernel: bool,
    pub is_driver: bool,
    pub is_interrupt: bool,
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructDecl {
    pub is_export: bool,
    pub is_packed: bool,
    pub name: String,
    pub type_params: Vec<String>,
    pub fields: Vec<StructField>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub is_export: bool,
    pub name: String,
    pub variants: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ModuleConnectDecl {
    pub alias: String,
    pub path: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct UseDecl {
    pub namespace: String,
    pub explicit_ext: Option<String>,
    pub allowed_caps: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeExpr {
    Named(String),
    Array(Box<TypeExpr>),
    Pointer(Box<TypeExpr>),
    Reference(Box<TypeExpr>),
    Optional(Box<TypeExpr>),
    Generic(String, Vec<TypeExpr>),
    Function {
        params: Vec<TypeExpr>,
        ret: Box<TypeExpr>,
    },
}

#[derive(Debug, Clone)]
pub enum MatchPattern {
    Wildcard,
    Int(i64),
    Bool(bool),
    String(String),
    EnumVariant(String, String),
    Range(i64, i64, bool), // (start, end, inclusive)
    Or(Vec<MatchPattern>),
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    ModAssign,
    BitAndAssign,
    BitOrAssign,
    BitXorAssign,
    ShlAssign,
    ShrAssign,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    SetDecl {
        name: String,
        is_const: bool,
        ty: Option<TypeExpr>,
        value: Expr,
        span: Span,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_ifs: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
        span: Span,
    },
    Loop {
        count: Expr,
        var_name: Option<String>,
        body: Vec<Stmt>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    ForRange {
        var_name: String,
        start: Expr,
        end: Expr,
        inclusive: bool,
        step: Option<Expr>,
        body: Vec<Stmt>,
        span: Span,
    },
    ForEach {
        var_name: String,
        iterable: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Defer {
        body: Vec<Stmt>,
        span: Span,
    },
    Match {
        expr: Expr,
        arms: Vec<MatchArm>,
        span: Span,
    },
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    UnsafeBlock {
        body: Vec<Stmt>,
        span: Span,
    },
    InlineAsm {
        template: String,
        span: Span,
    },
    AddFile {
        path: Expr,
        span: Span,
    },
    UiWindow {
        title: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    UiButton {
        label: Expr,
        on_click: Vec<Stmt>,
        span: Span,
    },
    ExprStmt(Expr, Span),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Neq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
    AddrOf,
    Deref,
}

#[derive(Debug, Clone)]
pub enum IsQueryKind {
    /// `is 2 * 2 = 4` or `is name = "Emir"` (negated when `is 2 * 2 not = 5`)
    Equal(Box<Expr>, Box<Expr>),
    /// `is (task) alive`, `is ("chrome.exe") running`, `is (x) even`, `is (x) not null`
    Predicate {
        subject: Box<Expr>,
        predicate: String,
    },
    /// `is 10 > 5`, `is a == b`, `is ready`
    Truth(Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntLit(i64, Span),
    FloatLit(f64, Span),
    BoolLit(bool, Span),
    CharLit(char, Span),
    StringLit(String, Span),
    NullLit(Span),
    Ident(String, Span),
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        type_args: Vec<TypeExpr>,
        args: Vec<Expr>,
        span: Span,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
        span: Span,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    ArrayLit {
        elements: Vec<Expr>,
        span: Span,
    },
    StructLit {
        name: String,
        type_args: Vec<TypeExpr>,
        fields: Vec<(String, Expr)>,
        span: Span,
    },
    MapLit {
        entries: Vec<(String, Expr)>,
        span: Span,
    },
    Cast {
        expr: Box<Expr>,
        target: TypeExpr,
        span: Span,
    },
    SizeOf {
        ty: TypeExpr,
        span: Span,
    },
    NullCoalesce {
        expr: Box<Expr>,
        fallback: Box<Expr>,
        span: Span,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
        span: Span,
    },
    IsQuery {
        kind: IsQueryKind,
        negated: bool,
        span: Span,
    },
    InterpString {
        parts: Vec<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::IntLit(_, s)
            | Expr::FloatLit(_, s)
            | Expr::BoolLit(_, s)
            | Expr::CharLit(_, s)
            | Expr::StringLit(_, s)
            | Expr::NullLit(s)
            | Expr::Ident(_, s)
            | Expr::Binary { span: s, .. }
            | Expr::Unary { span: s, .. }
            | Expr::Call { span: s, .. }
            | Expr::FieldAccess { span: s, .. }
            | Expr::Index { span: s, .. }
            | Expr::ArrayLit { span: s, .. }
            | Expr::StructLit { span: s, .. }
            | Expr::MapLit { span: s, .. }
            | Expr::Cast { span: s, .. }
            | Expr::SizeOf { span: s, .. }
            | Expr::NullCoalesce { span: s, .. }
            | Expr::Ternary { span: s, .. }
            | Expr::IsQuery { span: s, .. }
            | Expr::InterpString { span: s, .. } => s.clone(),
        }
    }
}
