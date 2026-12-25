use crate::bindings::codegen::{CodegenClass, SharedTokens};
use crate::bindings::runtime::RuntimeClass;
use crate::godot::RawGDClass;
use crate::type_id::type_id_to_u64;
use gobbind::{DynamicFn, FunctionInfo, WalkableFn};
use std::any::TypeId;
use std::rc::Rc;

mod codegen;
pub use self::codegen::{CodegenBinder, CodegenWalker};

mod runtime;
pub use self::runtime::{RuntimeBinder, RuntimeConverter, RuntimeWalker};

fn ffi_free_name(type_id: TypeId) -> String {
    let id = type_id_to_u64(type_id);
    format!("free_{id:016x}")
}

fn ffi_alloc_name(type_id: TypeId) -> String {
    let id = type_id_to_u64(type_id);
    format!("alloc_{id:016x}")
}

fn ffi_call_name<F: 'static>() -> String {
    let id = type_id_to_u64(TypeId::of::<F>());
    format!("call_{id:016x}")
}

/// Denotes types which can be exposed to Godot with a [`ClassBuilder`].
pub trait GodotClass: 'static {
    /// Exposed name of this class.
    const NAME: &str;

    /// Creates a new instance of this class.
    ///
    /// If you need to have a constructor that takes parameters, make a static constructor
    /// function and expose that.
    fn new() -> Self;
}

#[derive(Debug)]
enum ClassBuilderInner<Class> {
    Runtime(RuntimeClass<Class>),
    Codegen(CodegenClass),
}

/// Builder type for Godot-exposed classes.
#[derive(Debug)]
pub struct ClassBuilder<Class>(ClassBuilderInner<Class>);

impl<Class> ClassBuilder<Class>
where
    Class: GodotClass,
{
    fn new_codegen(inner: CodegenClass) -> Self {
        Self(ClassBuilderInner::<Class>::Codegen(inner))
    }

    fn new_runtime(ffi_class: Rc<RawGDClass>) -> Self {
        let inner = RuntimeClass::<Class>::new(ffi_class);
        Self(ClassBuilderInner::Runtime(inner))
    }
}

impl ClassBuilder<!> {
    fn new_codegen_static(inner: CodegenClass) -> Self {
        Self(ClassBuilderInner::<!>::Codegen(inner))
    }

    fn new_runtime_static(ffi_class: Rc<RawGDClass>) -> Self {
        let inner = RuntimeClass::<!>::new(ffi_class);
        Self(ClassBuilderInner::Runtime(inner))
    }
}

impl<Class> ClassBuilder<Class> {
    /// Registers a function as a class member.
    pub fn add_function<F, Dummy>(&mut self, f: F)
    where
        F: WalkableFn<'static, 'static, CodegenWalker, Dummy>,
        F: for<'walker> WalkableFn<'static, 'walker, RuntimeWalker<'walker>, Dummy>,
        F: for<'converter> DynamicFn<'static, 'converter, RuntimeConverter<'converter>, Dummy>,
    {
        let Some(info) = FunctionInfo::of::<F>() else {
            panic!("only functions in a #[gobbind] block can be added")
        };

        let is_static = !info.has_receiver();

        match &mut self.0 {
            ClassBuilderInner::Runtime(inner) => inner.add_function(f),
            ClassBuilderInner::Codegen(inner) => inner.add_function(info.name(), is_static, f),
        }
    }
}

pub trait GodotBinder {
    fn expose<Class>(&mut self) -> ClassBuilder<Class>
    where
        Class: GodotClass;

    fn expose_static(&mut self, name: impl ToString) -> ClassBuilder<!>;
}
