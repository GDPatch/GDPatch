use crate::godot::gdextension::api::API;
use crate::godot::gdextension::packed_byte_array::PackedByteArray;
use crate::godot::gdextension::string::{GDExtensionString, GDExtensionStringName};
use crate::godot::gdextension::sys::{
    GDExtensionCallError, GDExtensionCallErrorType, GDExtensionClassCreationInfo,
    GDExtensionClassInstancePtr, GDExtensionClassMethodArgumentMetadata,
    GDExtensionClassMethodFlags, GDExtensionClassMethodInfo, GDExtensionConstTypePtr,
    GDExtensionConstVariantPtr, GDExtensionInt, GDExtensionPropertyInfo, GDExtensionType,
    GDExtensionTypePtr, GDExtensionUninitializedVariantPtr, GDExtensionVariantPtr,
    GDExtensionVariantType,
};
use crate::godot::gdextension::variant::GDExtensionVariant;
use crate::godot::raw_bindings::{ConverterError, ConverterImpl, WalkerImpl};
use gobbind::{Consumes, Converter, DynamicFn, Provides, WalkArgument, WalkReturn, WalkableFn};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::{ffi::c_void, ptr};

const POINTER_SIZE_METADATA: GDExtensionClassMethodArgumentMetadata = const {
    #[cfg(not(target_pointer_width = "64"))]
    panic!("expected 64-bit pointers");

    GDExtensionClassMethodArgumentMetadata::IntIsUint64
};

#[derive(Debug, Default)]
struct OwnedArgument {
    pub type_: GDExtensionVariantType,
    pub name: Option<GDExtensionStringName>,
    pub class_name: Option<GDExtensionStringName>,
    pub hint: u32,
    pub hint_string: Option<GDExtensionString>,
    pub usage: u32,
    pub metadata: GDExtensionClassMethodArgumentMetadata,
}

impl OwnedArgument {
    pub fn new(type_: GDExtensionVariantType) -> Self {
        Self {
            type_,
            ..Default::default()
        }
    }

    pub fn as_raw(&self) -> GDExtensionPropertyInfo {
        GDExtensionPropertyInfo {
            type_: self.type_,
            name: self.name.as_ref().unwrap_or(&API.strings().empty_name),
            class_name: self
                .class_name
                .as_ref()
                .unwrap_or(&API.strings().empty_name),
            hint: self.hint,
            hint_string: self.hint_string.as_ref().unwrap_or(&API.strings().empty),
            usage: self.usage,
        }
    }
}

#[derive(Debug, Default)]
pub struct WalkerState {
    arguments: Vec<OwnedArgument>,
    return_type: Option<OwnedArgument>,
}

#[derive(Debug)]
pub struct VariantConverter {
    args: *const GDExtensionConstVariantPtr,
    remaining_args: usize,
    r#return: GDExtensionUninitializedVariantPtr,
}

impl Converter<'_> for VariantConverter {
    type Error = ConverterError;
}

impl VariantConverter {
    fn next_argument(&mut self) -> Result<&GDExtensionVariant, ConverterError> {
        if self.remaining_args == 0 {
            return Err(ConverterError::NotEnoughArguments);
        }

        let arg_ptr = unsafe { *self.args };
        unsafe {
            self.args = self.args.add(1);
        }
        self.remaining_args -= 1;

        unsafe { Ok(&*arg_ptr) }
    }
}

#[derive(Debug)]
pub struct PtrcallConverter {
    args: *const GDExtensionConstTypePtr,
    r#return: GDExtensionTypePtr,
}

impl Converter<'_> for PtrcallConverter {
    type Error = !;
}

impl PtrcallConverter {
    unsafe fn next_argument(&mut self) -> GDExtensionConstTypePtr {
        let arg_ptr = unsafe { *self.args };
        unsafe {
            self.args = self.args.add(1);
        }

        arg_ptr
    }
}

impl WalkArgument<'_, i64> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        let argument = OwnedArgument {
            type_: GDExtensionVariantType::Int,
            metadata: GDExtensionClassMethodArgumentMetadata::IntIsInt64,
            ..Default::default()
        };

        self.0.arguments.push(argument);
        Ok(())
    }
}

impl Provides<'_, i64> for VariantConverter {
    fn provide(&mut self) -> Result<i64, Self::Error> {
        let argument = self.next_argument()?;
        Ok(i64::from_variant(argument))
    }
}

impl Provides<'_, i64> for PtrcallConverter {
    fn provide(&mut self) -> Result<i64, Self::Error> {
        unsafe {
            let ptr = self.next_argument().cast::<i64>();
            Ok(*ptr)
        }
    }
}

impl WalkArgument<'_, PackedByteArray> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.0
            .arguments
            .push(OwnedArgument::new(GDExtensionVariantType::PackedByteArray));
        Ok(())
    }
}

impl Provides<'_, PackedByteArray> for VariantConverter {
    fn provide(&mut self) -> Result<PackedByteArray, Self::Error> {
        let argument = self.next_argument()?;
        Ok(PackedByteArray::from_variant(argument))
    }
}

impl Provides<'_, PackedByteArray> for PtrcallConverter {
    fn provide(&mut self) -> Result<PackedByteArray, Self::Error> {
        unsafe {
            let ptr = self.next_argument().cast::<PackedByteArray>();
            let r = &*ptr;
            Ok(r.clone())
        }
    }
}

impl WalkReturn<'_, i64> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        let return_type = OwnedArgument {
            type_: GDExtensionVariantType::Int,
            metadata: GDExtensionClassMethodArgumentMetadata::IntIsInt64,
            ..Default::default()
        };

        self.0.return_type = Some(return_type);
        Ok(())
    }
}

impl Consumes<'_, i64> for VariantConverter {
    fn consume(&mut self, value: i64) -> Result<(), Self::Error> {
        unsafe { value.to_variant(self.r#return) };
        Ok(())
    }
}

impl Consumes<'_, i64> for PtrcallConverter {
    fn consume(&mut self, value: i64) -> Result<(), Self::Error> {
        unsafe {
            let ptr = self.r#return.cast::<i64>();
            *ptr = value;
        }

        Ok(())
    }
}

impl WalkReturn<'_, PackedByteArray> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.0.return_type = Some(OwnedArgument::new(GDExtensionVariantType::PackedByteArray));
        Ok(())
    }
}

impl Consumes<'_, PackedByteArray> for VariantConverter {
    fn consume(&mut self, value: PackedByteArray) -> Result<(), Self::Error> {
        unsafe { value.to_variant(self.r#return) };
        Ok(())
    }
}

impl Consumes<'_, PackedByteArray> for PtrcallConverter {
    fn consume(&mut self, value: PackedByteArray) -> Result<(), Self::Error> {
        unsafe {
            let ptr = self.r#return.cast::<PackedByteArray>();
            *ptr = value;
        }

        Ok(())
    }
}

impl WalkReturn<'_, ()> for WalkerImpl {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.0.return_type = Some(OwnedArgument::new(GDExtensionVariantType::Nil));
        Ok(())
    }
}

impl Consumes<'_, ()> for VariantConverter {
    fn consume(&mut self, _: ()) -> Result<(), Self::Error> {
        unsafe { GDExtensionVariant::nil_into(self.r#return) };

        Ok(())
    }
}

impl Consumes<'_, ()> for PtrcallConverter {
    fn consume(&mut self, _: ()) -> Result<(), Self::Error> {
        Ok(())
    }
}

macro_rules! impl_for_ptr {
    ($($constness:ident)*) => {$(
        impl WalkArgument<'_, *$constness ()> for WalkerImpl {
            fn walk(&mut self) -> Result<(), Self::Error> {
                let argument = OwnedArgument {
                    type_: GDExtensionVariantType::Int,
                    metadata: POINTER_SIZE_METADATA,
                    ..Default::default()
                };

                self.0.arguments.push(argument);
                Ok(())
            }
        }

        impl Provides<'_, *$constness ()> for VariantConverter {
            fn provide(&mut self) -> Result<*$constness (), Self::Error> {
                let ptr: i64 = self.provide()?;
                Ok(ptr as *$constness ())
            }
        }

        impl Provides<'_, *$constness ()> for PtrcallConverter {
            fn provide(&mut self) -> Result<*$constness (), Self::Error> {
                let ptr: i64 = self.provide()?;
                Ok(ptr as *$constness ())
            }
        }

        impl WalkReturn<'_, *$constness ()> for WalkerImpl {
            fn walk(&mut self) -> Result<(), Self::Error> {
                self.0.return_type = Some(OwnedArgument {
                    type_: GDExtensionVariantType::Int,
                    metadata: POINTER_SIZE_METADATA,
                    ..Default::default()
                });

                Ok(())
            }
        }

        impl Consumes<'_, *$constness ()> for VariantConverter {
            fn consume(&mut self, value: *$constness ()) -> Result<(), Self::Error> {
                self.consume(value as i64)
            }
        }

        impl Consumes<'_, *$constness ()> for PtrcallConverter {
            fn consume(&mut self, value: *$constness ()) -> Result<(), Self::Error> {
                self.consume(value as i64)
            }
        }
    )*};
}

impl_for_ptr!(const mut);

#[derive(Debug)]
pub enum ConverterState {
    Variant(VariantConverter),
    Ptrcall(PtrcallConverter),
}

impl<'state, T> Consumes<'state, T> for ConverterImpl
where
    VariantConverter: Consumes<'state, T, Error = ConverterError>,
    PtrcallConverter: Consumes<'state, T, Error = !>,
{
    fn consume(&mut self, value: T) -> Result<(), Self::Error> {
        match &mut self.0 {
            ConverterState::Variant(inner) => inner.consume(value),
            ConverterState::Ptrcall(inner) => inner.consume(value).or_else(|_| unreachable!()),
        }
    }
}

impl<'state, T> Provides<'state, T> for ConverterImpl
where
    VariantConverter: Provides<'state, T, Error = ConverterError>,
    PtrcallConverter: Provides<'state, T, Error = !>,
{
    fn provide(&mut self) -> Result<T, Self::Error> {
        match &mut self.0 {
            ConverterState::Variant(inner) => inner.provide(),
            ConverterState::Ptrcall(inner) => inner.provide().or_else(|_| unreachable!()),
        }
    }
}

#[derive(Debug)]
pub struct GDClassImpl {
    userdata: ManuallyDrop<Box<ClassUserData>>,
}

#[derive(Debug)]
struct ClassUserData {
    pub class_name: GDExtensionStringName,
}

unsafe extern "C" fn call_impl<Fn, Dummy>(
    method_userdata_ptr: *mut c_void,
    p_instance: GDExtensionClassInstancePtr,
    p_args: *const GDExtensionConstVariantPtr,
    p_argument_count: GDExtensionInt,
    r_return: GDExtensionVariantPtr,
    r_error: *mut GDExtensionCallError,
) where
    Fn: DynamicFn<'static, 'static, ConverterImpl, Dummy>,
{
    debug_assert!(p_instance.is_null());

    // TODO: check if too many arguments
    let method_userdata = unsafe { &*method_userdata_ptr.cast::<Fn>() };

    let mut converter = ConverterImpl(ConverterState::Variant(VariantConverter {
        args: p_args,
        remaining_args: p_argument_count as usize,
        r#return: r_return.cast::<MaybeUninit<GDExtensionVariant>>(),
    }));

    let result = method_userdata.call_dynamic(&mut converter);

    if let Err(error) = result {
        let engine_error = match error {
            ConverterError::NotEnoughArguments => GDExtensionCallError {
                error: GDExtensionCallErrorType::ErrorTooFewArguments,
                argument: 0,
                expected: 0,
            },
        };

        unsafe {
            *r_error = engine_error;
        }
    }
}

unsafe extern "C" fn ptrcall_impl<Fn, Dummy>(
    method_userdata_ptr: *mut c_void,
    p_instance: GDExtensionClassInstancePtr,
    p_args: *const GDExtensionConstTypePtr,
    r_ret: GDExtensionTypePtr,
) where
    Fn: DynamicFn<'static, 'static, ConverterImpl, Dummy>,
{
    debug_assert!(p_instance.is_null());

    let method_userdata = unsafe { &*method_userdata_ptr.cast::<Fn>() };

    let mut converter = ConverterImpl(ConverterState::Ptrcall(PtrcallConverter {
        args: p_args,
        r#return: r_ret,
    }));

    let Ok(()) = method_userdata.call_dynamic(&mut converter) else {
        // ptrcall implementation has `type Error = !`
        unreachable!()
    };
}

impl GDClassImpl {
    pub fn new(class_name: &str) -> Self {
        let class_userdata = ManuallyDrop::new(Box::new(ClassUserData {
            class_name: class_name.into(),
        }));

        let class_info = GDExtensionClassCreationInfo {
            is_virtual: 0,
            is_abstract: 0,
            set_func: None,
            get_func: None,
            get_property_list_func: None,
            free_property_list_func: None,
            property_can_revert_func: None,
            property_get_revert_func: None,
            notification_func: None,
            to_string_func: None,
            reference_func: None,
            unreference_func: None,
            create_instance_func: None,
            free_instance_func: None,
            get_virtual_func: None,
            get_rid_func: None,
            class_userdata: Box::as_ptr(&class_userdata) as *mut c_void,
        };

        unsafe {
            (API.interface.classdb_register_extension_class)(
                API.library,
                &raw const class_userdata.class_name,
                &raw const API.strings().object,
                &raw const class_info,
            );
        }

        Self {
            userdata: class_userdata,
        }
    }

    pub fn add_function<Fn, Dummy>(&self, name: &str, function: Fn)
    where
        Fn: WalkableFn<'static, 'static, WalkerImpl, Dummy>,
        Fn: DynamicFn<'static, 'static, ConverterImpl, Dummy>,
    {
        let name = GDExtensionStringName::from(name);

        let mut walker = WalkerImpl(WalkerState::default());
        let Ok(()) = function.walk(&mut walker);

        let return_type = walker.0.return_type.as_ref().map(|t| t.as_raw());

        let arguments = walker
            .0
            .arguments
            .iter()
            .map(|t| t.as_raw())
            .collect::<Vec<_>>();

        let arguments_metadata = walker
            .0
            .arguments
            .iter()
            .map(|t| t.metadata)
            .collect::<Vec<_>>();

        let method_info = GDExtensionClassMethodInfo {
            name: &name,
            method_userdata: &function as *const Fn as *mut c_void,

            call_func: call_impl::<Fn, _>,
            ptrcall_func: ptrcall_impl::<Fn, _>,
            method_flags: GDExtensionClassMethodFlags::STATIC.0 as u32,

            has_return_value: if return_type.is_some() { 1 } else { 0 },
            return_value_info: if let Some(info) = return_type {
                &raw const info
            } else {
                ptr::null()
            },
            return_value_metadata: walker.0.return_type.map(|t| t.metadata).unwrap_or_default(),

            argument_count: arguments.len() as u32,
            arguments_info: arguments.as_ptr(),
            arguments_metadata: arguments_metadata.as_ptr(),

            default_argument_count: 0,
            default_arguments: ptr::null_mut(),
        };

        unsafe {
            (API.interface.classdb_register_extension_class_method)(
                API.library,
                &self.userdata.class_name,
                &raw const method_info,
            );
        }
    }
}

impl Drop for GDClassImpl {
    fn drop(&mut self) {
        unsafe {
            (API.interface.classdb_unregister_extension_class)(
                API.library,
                &self.userdata.class_name,
            );

            ManuallyDrop::drop(&mut self.userdata);
        }
    }
}
