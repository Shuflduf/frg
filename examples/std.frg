// NOT PROPER GRAMMAR, DO NOT TRY AND RUN THIS EXAMPLE

// used with
mod std = @import("std")

std.time
	// TODO
	type Instant // stores seconds and nanoseconds
	type Duration // stores seconds and nanoseconds
	int(&Instant) unix_time // seconds
	Instant() now // ex std.time.now()

std.collections
	type(type) list // ex: list(int)
	list(Ord)(&list(Ord)) sorted
	void(&list(Ord)) sort
	Add(&list(Add)) sum

	Any(&list(Any)) pop
	void(&list(Any), Any) push

	list(Any) impl Add // ex: [1, 2] + [2, 5]

std.traits
	// kinda like std::cmp::Ord
	type OrdResult = enum { Greater, Less, Equal }
	trait Ord { OrdResult(&Ord, &Ord) cmp } // <, >, <=, >=

	trait Eql { bool(&Eql, &Eql) cmp } // ==
	trait Add { Add(&Add, &Add) sum } // +, +=
	trait Sub { Sub(&Sub, &Sub) dif } // -, -=
	trait Mul { Mul(&Mul, &Mul) prd } // *, *=
	trait Div { Div(&Div, &Div) quo } // /, /=
	trait Mod { Mod(&Mod, &Mod) rmd } // %, %=
	trait Neg { Neg(&Neg) neg } // -

std.rand
	int() rand_int // any random int
	int(int, int) rand_int_range // min and max (right exclusive)
	float() rand_float // 0.0 - 1.0
	float(float, float) rand_float_range // min and max (right exclusive)
	
	
