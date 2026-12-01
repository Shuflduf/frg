mod std = @import("std")

std.time
	// TODO
	type Instant
	type Duration
	int(&Instant) unix_time
	Instant std.time.now()

std.list
	type(type) list // ex: list(int)
	list(Ord)(&list(Ord)) sorted
	void(&list(Ord)) sort
	void(&list(Add)) sum
	&list(Ord) impl Add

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
