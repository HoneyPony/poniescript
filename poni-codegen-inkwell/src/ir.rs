// Notes on IR...
//
// - We want a Type system that supports int, float, bool as stack-allocated values
//   that are easy to translate to/from LLVM values as needed
// - Type system needs to know the size and align of each type
// - Also needs to have class values that are treated as pointers
// - Also needs struct types that are treated as structs
//
// Need source location information in the IR. Not sure the best way to do it
// but it is necessasry.
//
// Likely want a Place system rather than trying to have separate Assign/Set/SetIdx
// nodes.
//
// For binary operators (+ - etc), use a desugaring system where all but primitive
// types get desugared into functions (marked 'inline' in the C sense).
//
// Necessary IR nodes...
// - Allocate
// - Load(Place)
// - Store(Place, Expr)
// - Binary/Unary for primitives
// - If
// - Loop (possibly with 'cont' section; possibly a while loop)
// - Goto or Break/Continue
// - Call and some kind of indirect call
// - Bounds check / array index of some sort
// - Literals
// - Variables? Maybe covered by Load
//
// There will also be complications surrounding virtual method dispatch, garbage
// collection, etc. Sum types will likely be a bit tricky.
//
// The idea is to provide an IR that is not necessarily safe (like PonieScript
// itself intends to be), but one that broadly pulls out the shared logic when
// compiling to LLVM/C (i.e. the allocation of temporaries, management of GC
// slots, etc) and hopefully simplifies the true backend side of things (e.g.
// no distinction between tuple/struct, etc).

// Example desugaring...
// var cond = false;
// some_fn(if cond {
//     (4, 5)
// }
// else {
//     (6, 7)
// });
//
//   vvvvvvvvvvvvv
//
// %cond = alloca(Bool);
// %tmp0 = alloca(Struct { int x, int y });
// ...
// If (%cond, [Store(Place(%tmp0.0), Literal(4)), Store(Place(%tmp0.1), Literal(5))], [...])
// Call(some_fn, %tmp0) 
//
// ----------
// class Horse { var x: int; var y: int; }
// var h = new Horse { x: 5, y: 13 };
// 
//   vvvvvvvvvvvvvvvvv
//
// %h = alloca(Ptr<Horse>);
// Store(Place(%h.x), Literal(5));
// Store(Place(%h.y), Literal(13));
// Note how this lets both LLVM and C generate the constructor without having to know anything about constructors