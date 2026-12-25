use std::sync::Arc;

use inkwell::{AddressSpace, builder::Builder, context::Context, module::Linkage, targets::Target, types::PointerType, values::{FloatValue, FunctionValue, IntValue, PointerValue}};
use poniescript_core::{Args, db::*, expr::*, lexer::Tok, typ::*};

mod output;

macro_rules! llvm_name {
    ($s:expr) => { $s }
}

struct StructInfo {
    size: u32,
    align: u32,
}

enum ExprValue<'ctx> {
    Int(IntValue<'ctx>),
    Float(FloatValue<'ctx>),
    Ptr(PointerValue<'ctx>),
    Struct(PointerValue<'ctx>, StructInfo),
    Void,
}

impl<'ctx> ExprValue<'ctx> {
    fn unwrap_int(&self) -> IntValue<'ctx> {
        match self {
           ExprValue::Int(v) => *v,
            _ => panic!("ICE: Unexpected non-integer value in codegen")
        }
    }
}

struct Codegen<'db, 'ctx> {
    db: &'db Db,

    context: &'ctx Context,

    module: inkwell::module::Module<'ctx>,

    builder: Builder<'ctx>,
    alloca: Builder<'ctx>,

    ptr_type: PointerType<'ctx>, // For convenience

    cur_fun: Option<FunctionValue<'ctx>>,
}

impl<'db, 'ctx> Codegen<'db, 'ctx> {
    pub fn new(db: &'db Db, context: &'ctx Context) -> Self {
        Codegen {
            db,
            context,
            module: context.create_module("all"),
            builder: context.create_builder(),
            alloca: context.create_builder(),

            ptr_type: context.ptr_type(AddressSpace::default()),

            cur_fun: None,
        }
    }

    fn stmt(&mut self, ast: &AstReadonly, stmt: StmtId) -> Option<ExprValue<'ctx>> {
        let stmt = ast.stmts.get(stmt);
        match stmt {
            Stmt::Declare(declare) => todo!(),
            Stmt::Expression(expression) => {
                Some(self.expr(ast, expression.expression))
            },
            Stmt::ClassDeclare(class_declare) => todo!(),
        }
    }

    fn expr(&mut self, ast: &AstReadonly, expr: ExprId) -> ExprValue<'ctx> {
        let expr = ast.exprs.get(expr);
        match expr {
            Expr::AllocateClosure(allocate_closure) => {
                // TODO: Actually allocate the closure.
                self.expr(ast, allocate_closure.inner)
            },
            Expr::Binary(binary) => {
                let lhs = self.expr(ast, binary.left);
                let rhs = self.expr(ast, binary.right);

                match (lhs, rhs) {
                    (ExprValue::Int(lhs), ExprValue::Int(rhs)) => {
                        let val = match binary.op {
                            Tok::Plus => self.builder.build_int_add(lhs, rhs, llvm_name!("add")),
                            Tok::Minus => self.builder.build_int_sub(lhs, rhs, llvm_name!("sub")),
                            Tok::Star => self.builder.build_int_mul(lhs, rhs, llvm_name!("mul")),
                            Tok::Slash => self.builder.build_int_signed_div(lhs, rhs, llvm_name!("div")),
                            _ => panic!("ICE: Unknown binary operator"),
                        }.unwrap();

                        ExprValue::Int(val)
                    }
                    (ExprValue::Float(lhs), ExprValue::Float(rhs)) => {
                        let val = match binary.op {
                            Tok::Plus => self.builder.build_float_add(lhs, rhs, llvm_name!("add")),
                            Tok::Minus => self.builder.build_float_sub(lhs, rhs, llvm_name!("sub")),
                            Tok::Star => self.builder.build_float_mul(lhs, rhs, llvm_name!("mul")),
                            Tok::Slash => self.builder.build_float_div(lhs, rhs, llvm_name!("div")),
                            _ => panic!("ICE: Unknown binary operator"),
                        }.unwrap();

                        ExprValue::Float(val)
                    }
                    _ => {
                        panic!("ICE: Unknown types in binary operator")
                    }
                }
            },
            Expr::Unary(unary) => {
                let inner = self.expr(ast, unary.inner);

                if unary.op == Tok::Not {
                    // Must be a boolean, i.e. i1.
                    let inner = inner.unwrap_int();
                    return ExprValue::Int(self.builder.build_not(inner, llvm_name!("not")).unwrap());
                }

                match unary.op {
                    Tok::Plus => { return inner; }
                    Tok::Minus => {
                        match inner {
                            ExprValue::Int(v) => {
                                ExprValue::Int(self.builder.build_int_neg(v, llvm_name!("neg")).unwrap())
                            }
                            ExprValue::Float(v) => {
                                ExprValue::Float(self.builder.build_float_neg(v, llvm_name!("neg")).unwrap())
                            }
                            _ => panic!("ICE: Unknown unary operator type")
                        }
                    }
                    _ => {
                        panic!("ICE: Unknown unary operator")
                    }
                }
            },
            Expr::Comparison(comparison) => todo!(),
            Expr::Variable(variable) => todo!(),
            Expr::Logical(logical) => todo!(),
            Expr::FunCall(fun_call) => todo!(),
            Expr::BuiltinCall(builtin_call) => todo!(),
            Expr::BuiltinCapture(builtin_capture) => todo!(),
            Expr::FunDeclare(fun_declare) => todo!(),
            Expr::ValCall(val_call) => todo!(),
            Expr::FunCapture(fun_capture) => todo!(),
            Expr::Assign(assign) => todo!(),
            Expr::UnboundAssign(unbound_assign) => todo!(),
            Expr::NumLiteral(num_literal) => {
                match self.db.get(num_literal.typ) {
                    Type::Int => {
                        // Must get value from the literal. This really should be done in the front-end...
                        let value = self.db.get(num_literal.contents.lexeme).parse::<i64>().expect("ICE: Bad integer literal; needs frontend work");
                        ExprValue::Int(self.context.i64_type().const_int(value as u64, true))
                    },
                    Type::Float => {
                        let value = self.db.get(num_literal.contents.lexeme).parse::<f64>().expect("ICE: Bad float literal; needs frontend work");
                        ExprValue::Float(self.context.f32_type().const_float(value))
                    },
                    _ => {
                        panic!("ICE: Unimplemented numerical literal type")
                    }
                }
            },
            Expr::StrLiteral(str_literal) => todo!(),
            Expr::BoolLiteral(bool_literal) => {
                let value = if bool_literal.value { 1 } else { 0 };
                ExprValue::Int(self.context.bool_type().const_int(value, false))
            },
            Expr::Block(block) => {
                // TODO: Need to allocate a value for the block, maybe? Not sure...
                let mut value = None;
                for stmt in &block.stmts {
                    value = self.stmt(ast, *stmt);
                }

                if self.db.type_generates_value(block.typ) {
                    return value.expect("ICE: Expected this block to generate a value due to its type");
                }
                // No value, return that as such.
                return ExprValue::Void;
            },
            Expr::If(_) => todo!(),
            Expr::Print(print) => todo!(),
            Expr::Str(_) => todo!(),
            Expr::New(_) => todo!(),
            Expr::Get(get) => todo!(),
            Expr::Set(set) => todo!(),
            Expr::SelfVal(self_val) => todo!(),
            Expr::ArrayLit(array_lit) => todo!(),
            Expr::Index(index) => todo!(),
            Expr::SetIndex(set_index) => todo!(),
            Expr::MakeTuple(make_tuple) => todo!(),
            Expr::MakeRange(make_range) => todo!(),
            Expr::Promote(promote) => todo!(),
            Expr::Lerp(lerp) => todo!(),
            Expr::MakeSumType(make_sum_type) => todo!(),
            Expr::OptionElse(option_else) => todo!(),
            Expr::Loop(_) => todo!(),
            Expr::Break(_) => todo!(),
            Expr::Continue(_) => todo!(),
            Expr::Return(_) => todo!(),
            Expr::WhileLoop(while_loop) => todo!(),
            Expr::ForLoop(for_loop) => todo!(),
            Expr::Unbound(_) | Expr::UnboundFunCapture(_) | Expr::Undefined(_) => { panic!("ICE: Bad expr in codegen"); }
        }
    }

    fn store_value(&self, dest_addr: PointerValue<'ctx>, value: ExprValue<'ctx>) {
        match value {
            ExprValue::Int(int_value) => {
                let store_insn = self.builder.build_store(dest_addr, int_value).unwrap();
                store_insn.set_alignment(8).unwrap(); // TODO: Need to figure out how to carry this info around...
            }
            ExprValue::Float(float_value) => {
                self.builder.build_store(dest_addr, float_value).unwrap();
            },
            ExprValue::Ptr(pointer_value) => {
                // Copying the pointer value to the destination slot. This is e.g.
                // if we have an alloca storing a class type, and we want to copy
                // a temporary into it.
                self.builder.build_store(dest_addr, pointer_value).unwrap();
            },
            ExprValue::Struct(pointer_value, si) => {
                // Memcopying the value from the given value into the destination
                // slot. This is e.g. if we have a struct temporary that needs to
                // move to its final stack slot or return value slot.
                let size_value = self.context.i64_type().const_int(si.size as u64, false);
                self.builder.build_memcpy(dest_addr, si.align, pointer_value, si.align, size_value).unwrap();
            }
            ExprValue::Void => {
                // Nothing to do.
            },
        }
    }

    fn cur_fun(&self) -> FunctionValue<'ctx> {
        self.cur_fun.unwrap()
    }

    fn finish_return(&self, return_value: ExprValue<'ctx>) {
        // For now, the ABI we're using is basically: The return type is stored
        // at a pointer that is passed as the last argument.
        let last_arg = self.cur_fun().get_last_param().expect("PonieScript ABI requires last param");
        self.store_value(last_arg.into_pointer_value(), return_value);
        self.builder.build_return(None).unwrap(); // Unconditional return in any case
    }

    fn function(&mut self, ast: &AstReadonly, fun: FunId) {
        // Don't compile body-less functions (extern functions).
        let Some(body) = self.db.get(fun).expression else { return; };

        // TODO: Implement a specific calling convention for LLVM. I think the way
        // I will do this is to pass everything as pointers
        let fn_type = self.context.void_type().fn_type(&[
            self.ptr_type.into(), // The GC context.
            self.ptr_type.into(), // The closure.
            self.ptr_type.into(), // The return value (for now).
        ], false);
        let llvm_fun = self.module.add_function(self.db.get_fun_cname(fun), fn_type, Some(Linkage::External));

        self.cur_fun = Some(llvm_fun);

        let alloca_block = self.context.append_basic_block(llvm_fun, llvm_name!("alloca"));
        self.alloca.position_at_end(alloca_block);

        let logic_block = self.context.append_basic_block(llvm_fun, llvm_name!("entry"));
        self.builder.position_at_end(logic_block);

        let ret_val = self.expr(ast, body);
        self.finish_return(ret_val);

        // Allocas are all finished, build the jump to the logic.
        self.alloca.build_unconditional_branch(logic_block).unwrap();
    }
}

pub fn codegen(args: &Args, db: &Db, ast: Arc<AstReadonly>, output: Vec<Box<dyn std::io::Write + Send>>) -> std::io::Result<()> {
    let context = Context::create();

    let mut codegen = Codegen::new(db, &context);
    let ast = ast.as_ref();
    for fun in db.iter_fun() {
        codegen.function(ast, fun);
    }

    // WIP: Print LLVM IR while we develop the backend
    codegen.module.print_to_stderr();

    // WIP/TODO: Figure out how to drive compiler
    let tmp_file = std::fs::File::create("./llvm-wip.o").unwrap();
    output::compile_to_object(&codegen.module, Box::new(tmp_file))
}