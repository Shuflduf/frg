mod std = @import("std")

std.time
	// TODO
	type Instant
	type Duration
	int(&Instant) unix_time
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
