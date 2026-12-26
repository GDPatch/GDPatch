use crate::godot::{GodotBuffer, imp};
use gobbind::{
    Consumes, Converter, DynamicFn, Provides, WalkArgument, WalkReturn, WalkableFn, Walker,
};
use thiserror::Error;

// NOTE: gdextension/bindings.rs has impls on these types

#[derive(Debug, Error)]
pub enum ConverterError {
    #[error("caller didn't pass enough arguments")]
    NotEnoughArguments,
}

#[derive(Debug)]
pub struct WalkerImpl(pub(crate) imp::WalkerState);

impl Walker<'_> for WalkerImpl {
    type Error = !;
}

#[derive(Debug)]
pub struct ConverterImpl(pub(crate) imp::ConverterState);

impl Converter<'_> for ConverterImpl {
    type Error = ConverterError;
}

impl WalkArgument<'_, GodotBuffer> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkArgument::<imp::GodotBufferImpl>::walk(self)
    }
}

impl Provides<'_, GodotBuffer> for ConverterImpl {
    fn provide(&mut self) -> Result<GodotBuffer, Self::Error> {
        let inner = Provides::<imp::GodotBufferImpl>::provide(self)?;
        Ok(GodotBuffer(inner))
    }
}

impl WalkReturn<'_, GodotBuffer> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        WalkReturn::<imp::GodotBufferImpl>::walk(self)
    }
}

impl Consumes<'_, GodotBuffer> for ConverterImpl {
    fn consume(&mut self, value: GodotBuffer) -> Result<(), Self::Error> {
        Consumes::<imp::GodotBufferImpl>::consume(self, value.0)
    }
}

#[derive(Debug)]
pub struct RawGDClass(imp::GDClassImpl);

impl RawGDClass {
    pub fn new(class_name: &str) -> Self {
        Self(imp::GDClassImpl::new(class_name))
    }

    pub fn add_function<Fn, Dummy>(&self, name: &str, function: Fn)
    where
        Fn: WalkableFn<'static, 'static, WalkerImpl, Dummy>,
        Fn: DynamicFn<'static, 'static, ConverterImpl, Dummy>,
    {
        self.0.add_function(name, function)
    }
}
