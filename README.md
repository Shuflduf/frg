# frg
*Version 2.0* (or 4.0 if going by the Rust version)


<div align="center">

**Compiled[^1] Frogramming Language, made for ME**

</div>

# Showcase
```rs
mod std = @import("std")
use std.collections.list
use std.collections.map

type Frog = struct {
	str name,
	int age,
	int leg_count,
}

int(&Frog) jump = |jumping_frg| {
	if jumping_frg.leg_count > 0 {
		jumping_frg.leg_count -= 1
	}
	return jumping_frg.leg_count
}

list(Frog) swamp = []
map(str, int) frog_ages = { "greg" = 2, "grog" = 1, "josch" = 712 }	
Frog wisest_frg = Frog { name = "NONE", age = 0, leg_count = -1 }

for name in frog_ages {
  int age = frog_ages[name]
	Frog new_frg = Frog {
		name: name
		age: age,
		leg_count: 4,
	}

	if new_frg.age > wisest_frg.age {
		wisest_frg = new_frg
	}

	swamp.push(new_frg)
}

int jumps_remaining = wisest_frg.jump()
std.debug.print("{jumps_remaining} jumps left on {wisest_frg.name}")
```

# Features
## Types
- Integers (`int`)
- Floats (`float`)
- Strings (`str`)
- Booleans (`bool`)
- Lists (`list(int)`)
- Maps (`map(str, int)`)
- Functions (`int(str)`)
- Structs (`StructName`)
- Enums (`EnumName`)
- References (`&int`)
- Modules (`mod`)
- Void (`void`) (for functions that return nothing) (the value of `undefined` is void)
- Type (the type of types) (`type`)

## Plagiarized
### Variables (from C)
```rs
int value = 0
&int pointer = &value

// constants
float PI = 3.41
```

### Some pointer bullshit you can probably pull off
```rs
*&people[get_index()].pets[0] += calculate(*x + y[2] - z.age / 3 * 2) >= threshold * active
```

### Functions as values (from Java i think)
```rs
int(float, str)(std.collections.map(str, int())) average_java_developer = |get_score_map| {
	return |_my_float, my_str| {
		return get_score_map[my_str]()
	}
}
```

### Types as values (ruby?)
They're evaluated at comp time, so the functions have to be static or something
```rs
type(int) get_a_type = |id| {
	if id < 0 {
		return int
	} else if id > 0 {
		return float
	} else {
		return str
	}
}

get_a_type(-12) this_is_int = 0
get_a_type(25) this_is_float = 0.0
get_a_type(0) this_is_str = ""
```

### Parentheses (invented by Lisp):
```rs
(int) value = (5)
```

### Semicolons (invented by javascript because i hate javascript and i hate semicolons):
```rs
void nothing_good = undefined;
int value = 5;;;;;;;;;
```

semicolons are useless like 99% of the time they can be ommited
```rs
type() func = || {return int} func = || {return float} func() value = 2.4 value = 3.41
```

### STRUCTS!! FROM HIT LANGUAGE RUST!!
```rs
type Person = struct {
	int age,
	str name,
}
Person josch = Person {
	age = 912,
	name = "ojshsc"
}
```

### Dereferencing from Zig bc that syntax is nicee
```rs
&int var = &5
void(&int) increment = |to_update| {
	to_update.* += 1
}
increment(var)
```

### There's also normal dereferencing but thats boring
```rs
void(&int) increment = |to_update| {
	*to_update += 1
}
```

### If Statements
Keywords? I think? im not sure i blacked out when i was adding this part. this code might ont even run but its in my tests (from python? maybe lua?)
```rs
if thing {
} else if other_thing {
} else {
}
```

### wait no keywords are optional
```rs
if if if thing {
} else else else if if other_thing {
} else if if {
}
```

### Modules (from PEAK)
RUST!!!!! I LOVE PLAGIARIZING RUST!!!!!
```rs
mod maths = mod {
	int PI = 3.41
	// private variable
	int _internal = 0

	int(int, int) mult = |a, b| {
	  return a * b
	}
	int(int, int) div = |a, b| {
	  return a / b
	}

	int() increment = || {
		_internal += 1
		return _internal
	}
}

int result = maths.mult(7, 11)
int fucks_i_give = maths.increment() + maths.increment() // 3

use maths.mult
int result_but_with_use = mult(7, 11)

use maths.*
int result_but_with_wildcard = div(77, 11)
```

### Builtins
Also from Zig, builtins:
- `@import`: Imports another file from a path as a module
```rs
// lib.frg
int(int, int) add = |a, b| {
  return a + b
}

// main.frg
mod stuff = @import("lib.frg")

return stuff.add(7, 11)
```

### Traits (you're never gonna guess what language this one is from (hint: ITS RUST!!!!!!!!!!!!!!))
its also generics kinda?
```rs
trait Eval = trait {
	str(&Eval) get_name,
	int(&Eval, int) crunch,
}

int impl Eval {
	get_name = |self| {
		return "Integer"
	}
	crunch = |self, offset| {
		*self -= 1
		return self + offset
	}
}

str impl Eval {
	get_name = |self| {
		return "String"
	}
	crunch = |self, offset| {
		return self.len() + offset
	}
}

Eval generic_value = 1225

int(&Eval) do_smth = |value| {
	std.fmt.println(value.get_name())
	return value.crunch() * value.crunch()
}

int res1 = do_smth(&generic_value) // generic_value is 1223 now

generic_value = "fuck"

int res2 = do_smth(&generic_value)
```

Also `std.traits` has some traits that allow for operators to work
```rs
use std.traits.Add

type Frog = struct { int legs }

Frog impl Add {
	sum = |self, other| {
		return Frog { legs = *self.legs + *other.legs }
	}
}

Frog first = Frog { legs = 7 }
Frog second = Frog { legs = 11 }
Frog merged = first + second
```

### Comments (from like every language ever)
```rs
// theres the double slash version
# and the pound sign version
# and the hash version
# and the number sign version
-- and the double negative version
# and the hex version
# and the octothorp version
# and the sharp version
```

## Not Plagiarized Stuff (tm)
### Methods are just functions that take a reference for the first parameter
```rs
type Frog = struct { int legs }

Frog unsuspecting_frog = Frog { legs = 4 }

void(&Frog) kill = |self| {
	*self.legs -= 1
}
bool(&Frog) is_alive = |self| {
	return *self.legs <= 0
}

// all these are equal and interchangeable
unsuspecting_frog.kill()
kill(&unsuspecting_frog)
kill(&unsuspecting_frog)
unsuspecting_frog.kill()

bool noooooo = unsuspecting_frog.is_alive()
```

This also works on built in types
```rs
void(&int) inc = |self| {
	*self += 1
}

int value = 1
value.inc()
value.inc()
inc(&value)
```

### the parser is begging for its dear life
Basically anytime you see something that doesn't need to be there you can probably remove it. Or add extra.
```rs
// example: commas in maps
map(float, int) round_table = {
	0.0 = 0,,,,,
	0.1 = 0,,
	0.2 = 0,
	0.3 = 0
	0.4 = 0
	0.5 = 1,
	0.6 = 1,,
	0.7 = 1,,,,,
	0.8 = 1,,,,,,
	0.9 = 1,,,
	1.0 = 1,
}
```

### Voiding Values
When you call a function, it is **required** to use all of its values. If you don't need to use them, assign them to the special `_` variable, which discards its value when its set:
```rs
_ = returns_value()	
```

Theres a special keyword for this action: `void`
```rs
void returns_value()
```
Yes, it's the same void as the type.

> [!NOTE]
> The void keyword is optional
> ```rs
>	returns_value()
> ```

### Full Interpreter
This definetly isn't an excuse for making the interpreter before the compiler because it's easier. It's an intentionally designed feature trust me bro
```sh
frg run file.frg # uses interpreter to run file directly
frg build file.frg # compiles into a static binary
frg brun file.frg # builds and runs
```

[^1]: Currently an interpreted language, but it will be compiled eventually
