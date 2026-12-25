use std::sync::Arc;

use inkwell::{AddressSpace, builder::Builder, context::Context, module::Linkage, targets::Target, types::PointerType, values::{FloatValue, FunctionValue, IntValue, PointerValue}};
use poniescript_core::{Args, db::*, expr::*, lexer::Tok, typ::*};

mod output;
mod ir;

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
    Reg(TypedReg<'ctx>),
    Void,
}

/// Represents a "register" of any PonieScript type, that can be allocated at will.
/// Used for intermediate temporaries when we can't simply unilaterally build ExprValues.
#[derive(Clone, Copy)]
struct TypedReg<'ctx> {
    allocation: PointerValue<'ctx>,
    typ: TypId,
}

impl<'ctx> ExprValue<'ctx> {
    fn unwrap_int(&self) -> IntValue<'ctx> {
        match self {
           ExprValue::Int(v) => *v,
            _ => panic!("ICE: Unexpected non-integer value in codegen")
        }
    }

    fn normalize(self, codegen: &'ctx Codegen) -> ExprValue<'ctx> {
        if let ExprValue::Reg(reg) = self {
            // Unwrap the reg depending on the type.
            match codegen.db.get(reg.typ) {
                Type::Int => {
                    let val = codegen.builder.build_load(codegen.context.i64_type(), reg.allocation, llvm_name!("ldtmp"))
                        .unwrap();
                    return ExprValue::Int(val.into_int_value());
                }
                Type::Float => {
                    let val = codegen.builder.build_load(codegen.context.f64_type(), reg.allocation, llvm_name!("ldtmp"))
                        .unwrap();
                    return ExprValue::Float(val.into_float_value());
                }
                Type::Bool => {
                    let as_i8 = codegen.builder.build_load(codegen.context.i8_type(), reg.allocation, llvm_name!("ldtmp"))
                        .unwrap();
                    let ext = codegen.builder.build_int_truncate(as_i8.into_int_value(), codegen.context.bool_type(), llvm_name!("to_bool"))
                        .unwrap();
                    return ExprValue::Int(ext);
                }
                _ => todo!()
            }
        }
        else {
            return self;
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

    fn allocate_tmp(&mut self, typ: TypId, incoming_reg: Option<TypedReg<'ctx>>) -> TypedReg<'ctx> {
        if let Some(incoming) = incoming_reg && typ == incoming.typ {
            return incoming;
        }

        // TODO... this would be easier to do if we had a system of intermediate
        // types / structs. Also... it looks like we need to build structs in order
        // to be able to have multiple allocas anyway...
        let ptr = match self.db.get(typ) {
            Type::Int => self.alloca.build_alloca(self.context.i64_type(), llvm_name!("tmp")),
            Type::Float => self.alloca.build_alloca(self.context.f32_type(), llvm_name!("tmp")),
            _ => todo!()
        }.unwrap();

        TypedReg {
            allocation: ptr,
            typ,
        }
    }

    fn stmt(&mut self, ast: &AstReadonly, stmt: StmtId, reg: Option<TypedReg<'ctx>>) -> Option<ExprValue<'ctx>> {
        let stmt = ast.stmts.get(stmt);
        match stmt {
            Stmt::Declare(declare) => todo!(),
            Stmt::Expression(expression) => {
                Some(self.expr(ast, expression.expression, reg))
            },
            Stmt::ClassDeclare(class_declare) => todo!(),
        }
    }

    /// Calls expr() recursively, but forces the computed value to be stored into
    /// the given reg if it isn't already.
    fn fold_expr(&mut self, ast: &AstReadonly, expr: ExprId, reg: TypedReg<'ctx>) {
        let value = self.expr(ast, expr, Some(reg));
        if let ExprValue::Reg(got) = value && got.allocation == reg.allocation {
            return;
        }

        // Need to build a store into the register.
        self.store_value(reg.allocation, value);
    }

    #[must_use]
    fn expr(&mut self, ast: &AstReadonly, expr: ExprId, reg: Option<TypedReg<'ctx>>) -> ExprValue<'ctx> {
        let expr = ast.exprs.get(expr);
        match expr {
            Expr::AllocateClosure(allocate_closure) => {
                // TODO: Actually allocate the closure.
                self.expr(ast, allocate_closure.inner, reg)
            },
            Expr::Binary(binary) => {
                let lhs = self.expr(ast, binary.left, None);
                let rhs = self.expr(ast, binary.right, None);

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
                let inner = self.expr(ast, unary.inner, None);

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
                let Some((last, rest)) = block.stmts.split_last() else {
                    return ExprValue::Void;
                };

                for stmt in rest {
                    self.stmt(ast, *stmt, None);
                }

                // Pass reg into last expr in block
                let value = self.stmt(ast, *last, reg);

                if self.db.type_generates_value(block.typ) {
                    return value.expect("ICE: Expected this block to generate a value due to its type");
                }
                // No value, return that as such.
                return ExprValue::Void;
            },
            Expr::If(if_) => {
                // If expressions require that we build a Reg even if we end up
                // with a simple type like integers. This is because we aren't
                // building phi nodes ourselves, we're letting LLVM handle that.
                let reg = self.allocate_tmp(if_.typ, reg);

                let condition = self.expr(ast, if_.condition, None)
                    .normalize(self);

                let then_block = self.context.append_basic_block(self.cur_fun(), llvm_name!("if.then"));
                let else_block = self.context.append_basic_block(self.cur_fun(), llvm_name!("if.else"));
                let cont_block = self.context.append_basic_block(self.cur_fun(), llvm_name!("if.cont"));

                self.builder.build_conditional_branch(condition.unwrap_int(), then_block, else_block)
                    .unwrap();
                
                self.builder.position_at_end(then_block);
                self.fold_expr(ast, if_.then_branch, reg);
                self.builder.build_unconditional_branch(cont_block).unwrap();

                self.builder.position_at_end(else_block);
                if let Some(else_branch) = if_.else_branch {
                    self.fold_expr(ast, else_branch, reg);
                }
                else {
                    // TODO... how do we even handle Reg for void values?
                }
                self.builder.build_unconditional_branch(cont_block).unwrap();

                self.builder.position_at_end(cont_block);

                ExprValue::Reg(reg)
            },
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
                // TODO: Need to specially support booleans...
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
            ExprValue::Reg(reg) => {
                let align = 8;
                // TODO: Need real size values. Probably an intermediate IR would help..?
                let size_value = self.context.i64_type().const_int(8 as u64, false);
                self.builder.build_memcpy(dest_addr, align, reg.allocation, align, size_value).unwrap();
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

        let ret_val = self.expr(ast, body, None);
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