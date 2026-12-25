use crate::bindings::{
    ClassBuilder, GodotBinder, GodotClass, ffi_alloc_name, ffi_call_name, ffi_free_name,
};
use crate::godot::GodotBuffer;
use gdpatch_godot::gdscript::Token;
use gdpatch_godot::variant::Variant;
use gobbind::{WalkArgument, WalkReturn, WalkableFn, Walker};
use std::any::TypeId;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct CodegenClass {
    ffi_class: String,
    tokens: SharedTokens,
}

impl CodegenClass {
    const PTR_FIELD_NAME: &str = "_ptr";

    pub(super) fn new(
        ffi_class: String,
        tokens_rc: SharedTokens,
        class_name: String,
        type_id: Option<TypeId>,
    ) -> Self {
        let mut tokens = tokens_rc.borrow_mut();
        tokens.push(Token::Class);
        tokens.push(Token::Identifier(class_name.clone()));
        tokens.push(Token::Colon);
        tokens.push(Token::newline());
        tokens.push(Token::Indent);

        if let Some(type_id) = type_id {
            // var _ptr: int
            tokens.push(Token::Var);
            tokens.push(Token::Identifier(Self::PTR_FIELD_NAME.to_owned()));
            tokens.push(Token::Colon);
            tokens.push(Token::Identifier("int".to_owned()));
            tokens.push(Token::newline());

            //
            tokens.push(Token::newline());

            // func _init(ptr: int = 0) -> void:
            const PTR_ARG: &str = "ptr";
            tokens.push(Token::Func);
            tokens.push(Token::Identifier("_init".to_owned()));

            tokens.push(Token::ParenthesisOpen);

            tokens.push(Token::Identifier(PTR_ARG.to_owned()));
            tokens.push(Token::Colon);
            tokens.push(Token::Identifier("int".to_owned()));
            tokens.push(Token::Equal);
            tokens.push(Token::Literal(Variant::Int(0)));

            tokens.push(Token::ParenthesisClose);

            tokens.push(Token::ForwardArrow);
            tokens.push(Token::Identifier("void".to_owned()));
            tokens.push(Token::Colon);

            tokens.push(Token::newline());
            tokens.push(Token::Indent);

            //     if ptr == 0:
            tokens.push(Token::If);
            tokens.push(Token::Identifier(PTR_ARG.to_owned()));
            tokens.push(Token::EqualEqual);
            tokens.push(Token::Literal(Variant::Int(0)));
            tokens.push(Token::Colon);

            tokens.push(Token::newline());
            tokens.push(Token::Indent);

            //         ptr = GDPatchFFI.alloc_<id>()
            tokens.push(Token::Identifier(PTR_ARG.to_owned()));
            tokens.push(Token::Equal);
            tokens.push(Token::Identifier(ffi_class.clone()));
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(ffi_alloc_name(type_id)));
            tokens.push(Token::ParenthesisOpen);
            tokens.push(Token::ParenthesisClose);

            tokens.push(Token::newline());
            tokens.push(Token::Dedent);

            //
            tokens.push(Token::newline());

            //     self._ptr = ptr
            tokens.push(Token::_Self);
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(Self::PTR_FIELD_NAME.to_owned()));
            tokens.push(Token::Equal);
            tokens.push(Token::Identifier(PTR_ARG.to_owned()));

            tokens.push(Token::newline());
            tokens.push(Token::Dedent);

            //
            tokens.push(Token::newline());

            // func _notification(what: int) -> void:
            const WHAT_ARG: &str = "what";
            tokens.push(Token::Func);
            tokens.push(Token::Identifier("_notification".to_owned()));

            tokens.push(Token::ParenthesisOpen);

            tokens.push(Token::Identifier(WHAT_ARG.to_owned()));
            tokens.push(Token::Colon);
            tokens.push(Token::Identifier("int".to_owned()));

            tokens.push(Token::ParenthesisClose);

            tokens.push(Token::ForwardArrow);
            tokens.push(Token::Identifier("void".to_owned()));
            tokens.push(Token::Colon);

            tokens.push(Token::newline());
            tokens.push(Token::Indent);

            //     if what == NOTIFICATION_PREDELETE:
            tokens.push(Token::If);
            tokens.push(Token::Identifier(WHAT_ARG.to_owned()));
            tokens.push(Token::EqualEqual);
            tokens.push(Token::Identifier("NOTIFICATION_PREDELETE".to_owned()));
            tokens.push(Token::Colon);

            tokens.push(Token::newline());
            tokens.push(Token::Indent);

            //         GDPatchFFI.free_<id>(self._ptr)
            tokens.push(Token::Identifier(ffi_class.clone()));
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(ffi_free_name(type_id)));
            tokens.push(Token::ParenthesisOpen);

            tokens.push(Token::_Self);
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(Self::PTR_FIELD_NAME.to_owned()));

            tokens.push(Token::ParenthesisClose);
            tokens.push(Token::newline());

            //         self._ptr = 0
            tokens.push(Token::_Self);
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(Self::PTR_FIELD_NAME.to_owned()));
            tokens.push(Token::Equal);
            tokens.push(Token::Literal(Variant::Int(0)));

            tokens.push(Token::newline());
            tokens.push(Token::Dedent);
            tokens.push(Token::Dedent);

            tokens.push(Token::newline());

            // func _to_string() -> String:
            tokens.push(Token::Func);
            tokens.push(Token::Identifier("_to_string".to_owned()));
            tokens.push(Token::ParenthesisOpen);
            tokens.push(Token::ParenthesisClose);
            tokens.push(Token::ForwardArrow);
            tokens.push(Token::Identifier("String".to_owned()));
            tokens.push(Token::Colon);

            tokens.push(Token::newline());
            tokens.push(Token::Indent);

            //     return "<class_name>@0x%016ux" % self._ptr
            let sanitized_class_name = class_name.replace('%', "%%");
            let format_string = format!("{sanitized_class_name}@0x%016ux");
            tokens.push(Token::Return);
            tokens.push(Token::Literal(format_string.into()));
            tokens.push(Token::Percent);

            tokens.push(Token::_Self);
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(Self::PTR_FIELD_NAME.to_owned()));

            //
            tokens.push(Token::newline());
            tokens.push(Token::Dedent);

            //
            tokens.push(Token::newline());
        }

        drop(tokens);

        Self {
            ffi_class,
            tokens: tokens_rc,
        }
    }

    pub fn add_function<F, Dummy>(&mut self, name: &str, is_static: bool, f: F)
    where
        F: WalkableFn<'static, 'static, CodegenWalker, Dummy>,
    {
        let mut walker = CodegenWalker::new(!is_static);
        let Ok(()) = f.walk(&mut walker);

        let ffi_name = ffi_call_name::<F>();
        let new_tokens = walker.finish(name, is_static, &self.ffi_class, ffi_name);

        let mut guard = self.tokens.borrow_mut();
        guard.extend_from_slice(&new_tokens);
        drop(guard);
    }
}

#[derive(Debug)]
enum CodegenToken {
    Token(Token),
    Input,
}

impl From<Token> for CodegenToken {
    fn from(token: Token) -> Self {
        Self::Token(token)
    }
}

fn convert_codegen_to_normal(output: &mut Vec<Token>, tokens: Vec<CodegenToken>, input_name: &str) {
    for token in tokens {
        output.push(match token {
            CodegenToken::Token(inner) => inner,
            CodegenToken::Input => Token::Identifier(input_name.to_owned()),
        })
    }
}

#[derive(Debug)]
struct Argument {
    pub name: Cow<'static, str>,
    pub ty: Cow<'static, str>,
    pub converter_expr: Vec<CodegenToken>,
}

#[derive(Debug)]
pub struct CodegenWalker {
    waiting_for_receiver: bool,
    arguments: Vec<Argument>,
    return_type: Option<Argument>,
}

impl CodegenWalker {
    fn new(has_receiver: bool) -> Self {
        Self {
            waiting_for_receiver: has_receiver,
            arguments: Vec::new(),
            return_type: None,
        }
    }

    fn push_argument(
        &mut self,
        ty: impl Into<Cow<'static, str>>,
        converter_expr: Vec<CodegenToken>,
    ) {
        let name = format!("arg{}", self.arguments.len());

        self.arguments.push(Argument {
            name: name.into(),
            ty: ty.into(),
            converter_expr,
        });
    }

    fn set_return(&mut self, ty: impl Into<Cow<'static, str>>, converter_expr: Vec<CodegenToken>) {
        self.return_type = Some(Argument {
            name: Cow::Borrowed("__ret"),
            ty: ty.into(),
            converter_expr,
        })
    }

    pub fn finish(
        self,
        exposed_name: &str,
        is_static: bool,
        ffi_class: &str,
        ffi_name: String,
    ) -> Vec<Token> {
        assert!(
            !self.waiting_for_receiver,
            "non-static function missing receiver"
        );

        // func <name>(...) -> ...:
        let mut tokens = Vec::new();

        if is_static {
            tokens.push(Token::Static);
        }

        tokens.push(Token::Func);
        tokens.push(Token::Identifier(exposed_name.to_string()));
        tokens.push(Token::ParenthesisOpen);

        for (idx, argument) in self.arguments.iter().enumerate() {
            if idx != 0 {
                tokens.push(Token::Comma);
            }

            tokens.push(Token::Identifier(argument.name.to_string()));
            tokens.push(Token::Colon);
            tokens.push(Token::Identifier(argument.ty.to_string()));
        }

        tokens.push(Token::ParenthesisClose);
        tokens.push(Token::ForwardArrow);

        if let Some(return_type) = &self.return_type {
            tokens.push(Token::Identifier(return_type.ty.to_string()));
        } else {
            tokens.push(Token::Void);
        }

        tokens.push(Token::Colon);
        tokens.push(Token::newline());
        tokens.push(Token::Indent);

        if let Some(return_type) = &self.return_type {
            tokens.push(Token::Var);
            tokens.push(Token::Identifier(return_type.name.to_string()));
            tokens.push(Token::Colon);
            tokens.push(Token::Equal);
        }

        tokens.push(Token::Identifier(ffi_class.to_owned()));
        tokens.push(Token::Period);
        tokens.push(Token::Identifier(ffi_name));
        tokens.push(Token::ParenthesisOpen);

        let has_arguments = !is_static || !self.arguments.is_empty();

        if has_arguments {
            tokens.push(Token::newline());
            tokens.push(Token::Indent);
        }

        if !is_static {
            // self._ptr
            tokens.push(Token::_Self);
            tokens.push(Token::Period);
            tokens.push(Token::Identifier(CodegenClass::PTR_FIELD_NAME.to_owned()));

            tokens.push(Token::Comma);
            tokens.push(Token::newline());
        }

        for argument in self.arguments {
            convert_codegen_to_normal(&mut tokens, argument.converter_expr, &argument.name);
            tokens.push(Token::Comma);
            tokens.push(Token::newline());
        }

        if has_arguments {
            tokens.push(Token::Dedent);
        }

        tokens.push(Token::ParenthesisClose);
        tokens.push(Token::newline());

        if let Some(return_type) = self.return_type {
            tokens.push(Token::Return);
            convert_codegen_to_normal(&mut tokens, return_type.converter_expr, &return_type.name);

            tokens.push(Token::newline());
        }

        tokens.push(Token::Dedent);
        tokens
    }
}

impl Walker<'_> for CodegenWalker {
    type Error = !;
}

impl WalkArgument<'_, i64> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.push_argument("int", vec![CodegenToken::Input]);
        Ok(())
    }
}

impl WalkArgument<'_, GodotBuffer> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.push_argument("PackedByteArray", vec![CodegenToken::Input]);
        Ok(())
    }
}

impl WalkReturn<'_, i64> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.set_return("int", vec![CodegenToken::Input]);
        Ok(())
    }
}

impl WalkReturn<'_, GodotBuffer> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.set_return("PackedByteArray", vec![CodegenToken::Input]);
        Ok(())
    }
}

impl WalkReturn<'_, ()> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.return_type = None;
        Ok(())
    }
}

impl WalkArgument<'_, String> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.push_argument(
            "String",
            vec![
                CodegenToken::Input,
                Token::Period.into(),
                Token::Identifier("to_utf8_buffer".to_owned()).into(),
                Token::ParenthesisOpen.into(),
                Token::ParenthesisClose.into(),
            ],
        );
        Ok(())
    }
}

impl WalkReturn<'_, String> for CodegenWalker {
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.set_return(
            "String",
            vec![
                CodegenToken::Input,
                Token::Period.into(),
                Token::Identifier("get_string_from_utf8".to_owned()).into(),
                Token::ParenthesisOpen.into(),
                Token::ParenthesisClose.into(),
            ],
        );
        Ok(())
    }
}

impl<Class> WalkReturn<'_, Class> for CodegenWalker
where
    Class: GodotClass,
{
    fn walk(&mut self) -> Result<(), Self::Error> {
        self.set_return(
            Class::NAME,
            vec![
                Token::Identifier(Class::NAME.to_owned()).into(),
                Token::Period.into(),
                Token::Identifier("new".to_owned()).into(),
                Token::ParenthesisOpen.into(),
                CodegenToken::Input,
                Token::ParenthesisClose.into(),
            ],
        );

        Ok(())
    }
}

impl<'state, Class> WalkArgument<'state, &'state Class> for CodegenWalker
where
    Class: GodotClass,
{
    fn walk(&mut self) -> Result<(), Self::Error> {
        if self.waiting_for_receiver {
            // FIXME: this logic is rather ugly, ideally we would have a way to specify if an
            //  argument is a receiver or a regular argument
            self.waiting_for_receiver = false;
            return Ok(());
        }

        self.push_argument(
            Class::NAME,
            vec![
                CodegenToken::Input,
                Token::Period.into(),
                Token::Identifier(CodegenClass::PTR_FIELD_NAME.to_owned()).into(),
            ],
        );

        Ok(())
    }
}

pub type SharedTokens = Rc<RefCell<Vec<Token>>>;

#[derive(Debug)]
pub struct CodegenBinder {
    ffi_class: String,
    resulting_classes: Vec<(String, SharedTokens)>,
}

impl CodegenBinder {
    pub fn new(ffi_class: String) -> Self {
        Self {
            ffi_class,
            resulting_classes: Default::default(),
        }
    }

    pub fn finish(mut self) -> Vec<Token> {
        let mut result_tokens = Vec::new();

        self.resulting_classes
            .sort_unstable_by(|a, b| a.0.cmp(&b.0));

        for (_, tokens) in &self.resulting_classes {
            let guard = tokens.borrow();
            result_tokens.extend_from_slice(&guard);

            result_tokens.push(Token::newline());
            result_tokens.push(Token::Dedent);
        }

        result_tokens
    }

    fn allocate_class(&mut self, name: String, type_id: Option<TypeId>) -> CodegenClass {
        let tokens = SharedTokens::default();
        self.resulting_classes.push((name.clone(), tokens.clone()));

        CodegenClass::new(self.ffi_class.clone(), tokens, name, type_id)
    }
}

impl GodotBinder for CodegenBinder {
    fn expose<Class>(&mut self) -> ClassBuilder<Class>
    where
        Class: GodotClass,
    {
        let name = Class::NAME.to_owned();
        let type_id = TypeId::of::<Class>();
        let inner = self.allocate_class(name, Some(type_id));
        ClassBuilder::new_codegen(inner)
    }

    fn expose_static(&mut self, name: impl ToString) -> ClassBuilder<!> {
        let name = name.to_string();
        let class = self.allocate_class(name, None);
        ClassBuilder::new_codegen_static(class)
    }
}
