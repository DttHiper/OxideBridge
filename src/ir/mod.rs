pub mod visitor;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Struct(StructDef),
    Enum(EnumDef),
    Impl(ImplBlock),
    Function(FunctionDef),
    Const(ConstDef),
    TypeAlias { name: String, ty: Type },
    GlobalVar {
        name: String,
        ty: Type,
        init: Expr,
        is_extern: bool,
        is_static: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseSpec {
    pub name: String,
    pub template_args: Vec<Type>,
    pub is_virtual: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StaticField {
    pub name: String,
    pub ty: Type,
    pub init: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BitField {
    pub name: String,
    pub ty: Type,
    pub bits: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BitFieldGroup {
    pub group_name: String,
    pub backing_field: String,
    pub backing_ty: Type,
    pub fields: Vec<BitField>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<Field>,
    pub bases: Vec<BaseSpec>,
    pub static_fields: Vec<StaticField>,
    pub destructor: Option<Vec<Stmt>>,
    pub template_params: Vec<String>,
    pub is_polymorphic: bool,
    pub poly_root: Option<String>,
    pub bitfield_group: Option<BitFieldGroup>,
    pub is_self_ref_pinned: bool,
    pub is_generator: bool,
    pub generator_yield_ty: Option<Type>,
    pub is_forward_decl: bool,
    pub is_repr_c: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub is_pub: bool,
    pub default_init: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub is_repr_c: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub fields: EnumVariantKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EnumVariantKind {
    Unit,
    Tuple(Vec<Type>),
    Struct(Vec<Field>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplBlock {
    pub target: String,
    pub template_params: Vec<String>,
    pub methods: Vec<FunctionDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receiver {
    None,
    Ref,
    MutRef,
    Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDef {
    pub name: String,
    pub receiver: Receiver,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    pub is_pub: bool,
    pub is_const_method: bool,
    pub is_constructor: bool,
    pub is_move_ctor: bool,
    pub is_virtual: bool,
    pub is_override: bool,
    pub template_params: Vec<String>,
    pub lifetime_params: Vec<String>,
    pub is_variadic: bool,
    pub is_c_variadic: bool,
    pub is_coroutine: bool,
    pub operator_op: Option<String>,
    pub conv_target: Option<Type>,
    pub is_static: bool,
    pub is_inline: bool,
    pub is_extern: bool,
    pub is_test: bool,
    pub test_suite: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub mutable: bool,
    pub default_val: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstDef {
    pub name: String,
    pub ty: Type,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Void,
    Bool,
    Char,
    I8,
    I16,
    I32,
    I64,
    ISize,
    U8,
    U16,
    U32,
    U64,
    USize,
    F32,
    F64,
    String,
    Vec(Box<Type>),
    HashMap(Box<Type>, Box<Type>),
    BTreeMap(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Ref { inner: Box<Type>, mutable: bool },
    RValRef(Box<Type>),
    RawPtr { inner: Box<Type>, mutable: bool },
    StaticStr,
    StrSlice { lifetime: Option<String> },
    Slice { inner: Box<Type>, mutable: bool, lifetime: Option<String> },
    Cow { inner: Box<Type>, lifetime: Option<String> },
    FnPtr { params: Vec<Type>, ret: Box<Type> },
    FnType { params: Vec<Type>, ret: Box<Type> },
    Array(Box<Type>, Option<usize>),
    BoxedByteArray(usize),
    MaybeUninit(Box<Type>),
    Queue(Box<Type>),
    Mutex,
    MutexOf(Box<Type>),
    Arc(Box<Type>),
    Atomic(Box<Type>),
    CondVar,
    Thread,
    UniquePtr(Box<Type>),
    SharedPtr(Box<Type>),
    MemberFnPtr {
        class_name: String,
        params: Vec<Type>,
        ret: Box<Type>,
        is_const: bool,
    },
    BTreeSet(Box<Type>),
    HashSet(Box<Type>),
    Deque(Box<Type>),
    Stack(Box<Type>),
    PriorityQueue(Box<Type>),
    StringStream,
    Variant(Vec<Type>),
    GenericNamed(String, Vec<Type>),
    Tuple(Vec<Type>),
    Named(String),
    Auto,
}

impl Type {
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Type::I8
                | Type::I16
                | Type::I32
                | Type::I64
                | Type::ISize
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::USize
                | Type::F32
                | Type::F64
        )
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Type::I8
                | Type::I16
                | Type::I32
                | Type::I64
                | Type::ISize
                | Type::U8
                | Type::U16
                | Type::U32
                | Type::U64
                | Type::USize
        )
    }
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

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VarDecl {
        name: String,
        ty: Type,
        mutable: bool,
        init: Option<Expr>,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
    },
    ExprStmt(Expr),
    TailExpr(Expr),
    Return(Option<Expr>),
    If {
        cond: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    IfLetSome {
        binding: String,
        expr: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    IfLet {
        pattern: Pattern,
        expr: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    WhileLetSome {
        binding: String,
        expr: Expr,
        body: Vec<Stmt>,
    },
    Loop {
        body: Vec<Stmt>,
    },
    ForRange {
        var: String,
        start: Expr,
        end: Expr,
        inclusive: bool,
        step: Option<Expr>,
        body: Vec<Stmt>,
    },
    ForEach {
        var: String,
        by_ref: bool,
        by_mut_ref: bool,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    ForCStyle {
        init: Option<Box<Stmt>>,
        cond: Option<Expr>,
        step: Option<Box<Stmt>>,
        body: Vec<Stmt>,
    },
    Match {
        expr: Expr,
        arms: Vec<MatchArm>,
    },
    Break,
    Continue,
    Print {
        newline: bool,
        format: Option<String>,
        args: Vec<Expr>,
    },
    Delete(Expr),
    DropInPlace(Expr),
    Throw(Expr),
    TryCatch {
        try_body: Vec<Stmt>,
        catch_type: Option<String>,
        catch_var: Option<String>,
        catch_body: Vec<Stmt>,
        extra_catches: Vec<CatchClause>,
    },
    TryResultMatch {
        try_body: Vec<Stmt>,
        early_ret_ty: Option<Type>,
        catches: Vec<CatchClause>,
    },
    IfLetDowncast {
        var: String,
        target_type: String,
        expr: Expr,
        body: Vec<Stmt>,
    },
    Block(Vec<Stmt>),
    DoWhile {
        body: Vec<Stmt>,
        cond: Expr,
    },
    DuffSwitch {
        expr: Expr,
        cases: Vec<(i64, Vec<Stmt>)>,
        while_cond: Expr,
    },
    StructuredBind {
        vars: Vec<String>,
        init: Expr,
    },
    LockGuard {
        var: String,
        mutex: String,
    },
    StaticLocal {
        name: String,
        ty: Type,
        init: Expr,
    },
    CoYield(Expr),
    VaListInit(String),
    ForEachKV {
        k_var: String,
        v_var: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    ForEnumerate {
        idx_var: String,
        val_var: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    ForRangeRev {
        var: String,
        start: Expr,
        end: Expr,
        inclusive: bool,
        body: Vec<Stmt>,
    },
    Assert {
        cond: Expr,
    },
    AssertEq {
        left: Expr,
        right: Expr,
    },
    AssertNe {
        left: Expr,
        right: Expr,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatchClause {
    pub ty: Option<String>,
    pub var: Option<String>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard,
    IntLit(i64),
    BoolLit(bool),
    CharLit(char),
    StringLit(String),
    Range {
        start: i64,
        end: i64,
        inclusive: bool,
    },
    CharRange {
        start: char,
        end: char,
        inclusive: bool,
    },
    EnumVariant {
        enum_name: Option<String>,
        variant: String,
        bindings: Vec<String>,
    },
    StructVariant {
        enum_name: Option<String>,
        variant: String,
        fields: Vec<(String, String)>,
    },
    Some(String),
    None,
    Ok(String),
    Err(String),
    Binding(String),
    Or(Vec<Pattern>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureDefault {
    None,
    ByValue,
    ByRef,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LambdaCapture {
    pub name: String,
    pub by_ref: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    Ref,
    MutRef,
    Deref,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),
    CharLit(char),
    StringLit(String),
    Ident(String),
    SelfRef,
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Cast {
        expr: Box<Expr>,
        ty: Type,
    },
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    MethodCall {
        receiver: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    StaticCall {
        ty: String,
        method: String,
        args: Vec<Expr>,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
    },
    VecLit {
        elements: Vec<Expr>,
        repeat: Option<(Box<Expr>, Box<Expr>)>,
    },
    TupleLit(Vec<Expr>),
    SomeExpr(Box<Expr>),
    NoneExpr,
    EnumVariant {
        enum_name: String,
        variant: String,
        args: Vec<Expr>,
    },
    Format {
        format: String,
        args: Vec<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    IncDec {
        target: Box<Expr>,
        is_inc: bool,
        is_prefix: bool,
    },
    New {
        ty: String,
        args: Vec<Expr>,
        placement: Option<Box<Expr>>,
    },
    AddrOf(Box<Expr>),
    DynamicCast {
        target_type: String,
        expr: Box<Expr>,
    },
    NullPtr,
    ArrowAccess {
        object: Box<Expr>,
        field: String,
    },
    ArrowCall {
        receiver: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    StaticFieldRef {
        ty: String,
        field: String,
    },
    SizeOf(Type),
    Move(Box<Expr>),
    Lambda {
        default_capture: CaptureDefault,
        captures: Vec<LambdaCapture>,
        params: Vec<Param>,
        return_type: Type,
        is_mutable: bool,
        body: Vec<Stmt>,
    },
    MemberPtr {
        class_name: String,
        member: String,
    },
    ArrowMemberCall {
        object: Box<Expr>,
        member_fn: Box<Expr>,
        args: Vec<Expr>,
    },
    Comma(Box<Expr>, Box<Expr>),
    VaArg(Type),
    StreamWrite {
        stream: Box<Expr>,
        items: Vec<Expr>,
    },
    TupleGet {
        index: usize,
        tuple: Box<Expr>,
    },
    VariantHolds {
        ty: Type,
        variant: Box<Expr>,
    },
    VariantGet {
        ty: Type,
        variant: Box<Expr>,
    },
    UIntLit(u64, Type),
    OkExpr(Box<Expr>),
    ErrExpr(Box<Expr>),
    Try(Box<Expr>),
    StructVariantLit {
        enum_name: String,
        variant: String,
        fields: Vec<(String, Expr)>,
    },
    MatchExpr {
        expr: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    IfExpr {
        cond: Box<Expr>,
        then_branch: Vec<Stmt>,
        else_branch: Vec<Stmt>,
    },
    ArrayLit {
        elements: Vec<Expr>,
        repeat: Option<(Box<Expr>, usize)>,
    },
    BoxNew(Box<Expr>),
}
