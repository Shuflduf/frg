# frg
*Version 2.0*

<div align="center">

Compiled^[1] Frogramming Language

<div>

# Showcase
```rs
mod std = @import("std")
using std.collections.list
using std.collections.map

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
- Type (the type of types) (`type`)

## Plagiarized
Some pointer bullshit you can probably pull off (from C):
```rs
*&people[get_index()].pets[0] += calculate(*x + y[2] - z.age / 3 * 2) >= threshold * active
```

Functions as values (from Java i think):
```rs
int(float, str)(map(str, int())) average_java_developer = |get_score_map| { |my_int, my_float| { 5 } }
```

Parentheses (invented by Lisp):
```rs
(5)
```

Semicolons (invented by javascript because i hate javascript and i hate semicolons):
```rs
// scroll up to the part about semicolons i hate talking about them more than i need too
```

STRUCTS!! FROM HIT LANGUAGE RUST!!
```rs
type Person = struct {
	int age,
	str name,
}
Person josch = Person {
	age: 912,
	name: "ojshsc"
}
```

Dereferencing from Zig bc that syntax is nicee
```rs
&int var = &5
void(&int) increment = |to_update| {
	to_update.* += 1
}
increment(var)
```

There's also normal dereferencing but thats boring
```rs
void(&int) increment = |to_update| {
	*to_update += 1
}
```

## If Statements
Keywords? I think? im not sure i blacked out when i was adding this part. this code might ont even run but its in my tests (from python? maybe lua?)
```rs
if thing {
} else if other_thing {
} else {
}
```

wait no keywords are optional
```rs
if if if thing {
} else else else if if other_thing {
} else if if {
}
```

> [!NOTE]
>
> `else` is required due to technical limitations (treesitter).
> Getting rid of `if` is fine though.
> ```
> thing {
> } else other_thing {
> } else {
> }
> ```

## Structs and Maps
also maps and structs share the same syntax so they have to be declared in their declaration
```rs
// THIS IS FINE
Frog frg = { name: "frg", legs: 8, age: 3 }
map(str, int) slur_count = { "fuck": 9857, "shit: 8234", "i dont like rust": 494 }

// THIS WONT WORK
frg = { name: "no", legs: -199999, age: 94787367 }
slur_count = { "error": 9001 }

// I THINK REASSIGNING THEM IS FINE THOUGH
Frog frg = { name: "not frg", legs: -8, age: -3 }
map(str, int,, ) slur_count = { "darn": 9840928341 }
```

You can declare struct literals like its Rust if you need them inline:
```rs
Frog new_frg = mitose(Frog { name: "freg", legs: 1, age: 80 })
```

Also from Zig, builtins:
`@print`: Uses Rust's string interpolotation to `println!`
`@<type>`: Try casting to a certain BUILT IN type

## treesitter is begging for its dear life
Basically anytime you see something that doesn't need to be there you can probably remove it. Or add extra.
```rs
// example: commas in maps
map(float, int) round_table = {
	0.0: 0,,,,,
	0.1: 0,,
	0.2: 0,
	0.3: 0
	0.4: 0
	0.5: 1,
	0.6: 1,,
	0.7: 1,,,,,
	0.8: 1,,,,,,
	0.9: 1,,,
	1.0: 1,
}
```

## Voiding Values
When you call a function, its required to use all of it's values. If you don't need to use them, assign them to the special `_` variable, which discards its value when its set:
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

[1]: Currently an interpreted language, but it will be compiled eventually
