use crate::bindings::{
    ClassBuilder, GodotBinder, GodotClass, ffi_alloc_name, ffi_call_name, ffi_free_name,
};
use crate::godot::{
    ConverterError, ConverterImpl as RawConverterImpl, GodotAllocator, GodotBuffer, RawGDClass,
    WalkerImpl as RawWalkerImpl,
};
use gobbind::{
    Consumes, Converter, DynamicFn, Provides, WalkArgument, WalkReturn, WalkableFn, Walker,
};
use std::any::TypeId;
use std::marker::PhantomData;
use std::mem;
use std::rc::Rc;

#[derive(Debug)]
pub struct RuntimeClass<Class> {
    ffi_class: Rc<RawGDClass>,
    marker: PhantomData<Class>,
}

impl RuntimeClass<!> {
    pub fn new(ffi_class: Rc<RawGDClass>) -> Self {
        Self {
            ffi_class,
            marker: PhantomData,
        }
    }
}

fn box_class<Class>(class: Class) -> *mut () {
    let b = Box::new_in(class, GodotAllocator);
    let (ptr, GodotAllocator) = Box::into_raw_with_allocator(b);
    ptr.cast::<()>()
}

impl<Class> RuntimeClass<Class>
where
    Class: GodotClass,
{
    fn allocate() -> *mut () {
        box_class(Class::new())
    }

    fn free(ptr: *mut ()) {
        let b = unsafe { Box::from_raw_in(ptr.cast::<Class>(), GodotAllocator) };

        drop(b);
    }

    pub fn new(ffi_class: Rc<RawGDClass>) -> Self {
        let type_id = TypeId::of::<Class>();

        let alloc_name = ffi_alloc_name(type_id);
        ffi_class.add_function(&alloc_name, Self::allocate);

        let free_name = ffi_free_name(type_id);
        ffi_class.add_function(&free_name, Self::free);

        Self {
            ffi_class,
            marker: PhantomData,
        }
    }
}

impl<Class> RuntimeClass<Class> {
    pub fn add_function<F, Dummy>(&mut self, f: F)
    where
        F: WalkableFn<'static, 'static, RuntimeWalker, Dummy>,
        F: DynamicFn<'static, 'static, RuntimeConverter, Dummy>,
    {
        let wrapped = WrapperFn(f);
        let name = ffi_call_name::<F>();
        self.ffi_class.add_function(&name, wrapped);
    }
}

// FIXME: the goal of this walker/converter is to wrap the raw versions with more functionality,
//  assisted by the code generator. Due to some unfortunate API design and lifetime bounds, wrapping
//  a function with a different walker is surprisingly challenging without making the API less
//  ergonomic, so I'm choosing to transmute an `&mut Raw{Walker,Converter}Impl` to
//  `&mut Runtime{Walker,Converter}`. This is sound, but definitely not required.

#[derive(Debug)]
#[repr(transparent)]
pub struct RuntimeWalker(RawWalkerImpl);

impl Walker<'_> for RuntimeWalker {
    type Error = !;
}

#[derive(Debug)]
#[repr(transparent)]
pub struct RuntimeConverter(RawConverterImpl);

impl Converter<'_> for RuntimeConverter {
    type Error = ConverterError;
}

macro_rules! delegate_argument {
    ($($ty:ty),*$(,)?) => {
        $(
        impl WalkArgument<'_, $ty> for RuntimeWalker {
            fn walk(&mut self) -> Result<(), Self::Error> {
                WalkArgument::<$ty>::walk(&mut self.0)
            }
        }

        impl Provides<'_, $ty> for RuntimeConverter {
            fn provide(&mut self) -> Result<$ty, Self::Error> {
                Provides::<$ty>::provide(&mut self.0)
            }
        }
        )*
    };
}

macro_rules! delegate_return {
    ($($ty:ty),*$(,)?) => {
        $(
        impl WalkReturn<'_, $ty> for RuntimeWalker {
            fn walk(&mut self) -> Result<(), Self::Error> {
                WalkReturn::<$ty>::walk(&mut self.0)
            }
        }

        impl Consumes<'_, $ty> for RuntimeConverter {
            fn consume(&mut self, value: $ty) -> Result<(), Self::Error> {
                Consumes::<$ty>::consume(&mut self.0, value)
            }
        }
        )*
    };
}

delegate_argument!(i64, GodotBuffer);
delegate_return!(i64, GodotBuffer, ());

/// Wrapper type so we can delegate from the raw walker/converter to the runtime one.
#[derive(Debug)]
struct WrapperFn<Fn>(Fn);

macro_rules! delegate_wrapper {
    ($trait:ident $param_trait:ident $method_name:ident $inner:ident $outer:ident) => {
        impl<'env, Dummy, Fn> $trait<'env, 'static, $inner, Dummy> for WrapperFn<Fn>
        where
            Fn: $trait<'env, 'static, $outer, Dummy>,
        {
            fn $method_name<'lt>(
                &self,
                inner: &'lt mut $inner,
            ) -> Result<(), <$inner as $param_trait<'static>>::Error> {
                let wrapped = unsafe {
                    mem::transmute::<&'lt mut $inner, &'lt mut $outer>(inner)
                };
                self.0.$method_name(wrapped)
            }
        }
    };
}

delegate_wrapper!(WalkableFn Walker walk RawWalkerImpl RuntimeWalker);
delegate_wrapper!(DynamicFn Converter call_dynamic RawConverterImpl RuntimeConverter);

impl WalkArgument<'_, String> for RuntimeWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkArgument::<GodotBuffer>::walk(self)
    }
}

impl Provides<'_, String> for RuntimeConverter {
    fn provide(&mut self) -> Result<String, Self::Error> {
        let buffer = Provides::<GodotBuffer>::provide(self)?;
        let converted = String::from_utf8(buffer.to_vec()).expect("wtf");
        Ok(converted)
    }
}

impl WalkReturn<'_, String> for RuntimeWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkReturn::<GodotBuffer>::walk(self)
    }
}

impl Consumes<'_, String> for RuntimeConverter {
    fn consume(&mut self, value: String) -> Result<(), Self::Error> {
        let mut buffer = GodotBuffer::new();

        let bytes = value.as_bytes();
        buffer.resize(bytes.len());
        buffer[..].copy_from_slice(bytes);

        Consumes::<GodotBuffer>::consume(self, buffer)
    }
}

impl<Class> WalkReturn<'_, Class> for RuntimeWalker where Class: GodotClass {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkReturn::<*mut ()>::walk(&mut self.0)
    }
}

impl<Class> Consumes<'_, Class> for RuntimeConverter where Class: GodotClass {
    fn consume(&mut self, value: Class) -> Result<(), Self::Error> {
        let ptr = box_class(value);
        Consumes::<*mut ()>::consume(&mut self.0, ptr)
    }
}

impl<'state, Class> WalkArgument<'state, &'state Class> for RuntimeWalker where Class: GodotClass {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkArgument::<*mut ()>::walk(&mut self.0)
    }
}

impl<'state, Class> Provides<'state, &'state Class> for RuntimeConverter where Class: GodotClass {
    fn provide(&mut self) -> Result<&'state Class, Self::Error> {
        let ptr = Provides::<*mut ()>::provide(&mut self.0)?;

        // SAFETY: These pointers are constructed from `allocate` above, which returns a pointer
        // directly to the data.
        Ok(unsafe {
            &*ptr.cast::<Class>()
        })
    }
}

#[derive(Debug)]
pub struct RuntimeBinder {
    ffi_class: Rc<RawGDClass>,
}

impl RuntimeBinder {
    pub(crate) fn new(ffi_class: Rc<RawGDClass>) -> Self {
        Self { ffi_class }
    }
}

impl GodotBinder for RuntimeBinder {
    fn expose<Class>(&mut self) -> ClassBuilder<Class>
    where
        Class: GodotClass,
    {
        ClassBuilder::new_runtime(self.ffi_class.clone())
    }

    fn expose_static(&mut self, _name: impl ToString) -> ClassBuilder<!> {
        ClassBuilder::new_runtime_static(self.ffi_class.clone())
    }
}
