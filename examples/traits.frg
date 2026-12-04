// traits are generic types
// functions can either accept specific types or generic types (traits)
// functions can also accept the Any trait, which is a trait that every type impls, ex. list(Any) impl Add

trait Smash = trait {
	int(&Smash, int) crunch,
	str(&Smash) name,
}

int impl Smash {
	crunch = |self, other| {
		return self + other
	}
	name = |self| {
		if self == 1 {
			return "real"
		} else {
			return "fake"
		}
	}
}

str impl Smash {
	crunch = |self, other| {
		return self.len() + other
	}
	name = |self| {
		return self + " the fucker"
	}
}

Smash my_str = "nine"
Smash my_int = 11

void(Smash) shitter = |shit| {
	shit.crunch(4)
	Smash.crunch(&shit, 4)
}
shitter(7)
shitter("seven")

str impl std.traits.Ord {
	cmp = |self, other| {
		if self.len() > other.len() {
			return std.traits.OrdResult.Greater
		} else if other.len() > self.len() {
			return std.traits.OrdResult.Less
		} else {
			return std.traits.OrdResult.Equal
		}
	}
}

bool is_longer = "hiiiiiiii" > "byee"

type vec2 = struct { int x, int y }

mod has_impls = mod {
	impl vec2_add = vec2 impl std.traits.Add {
		sum = |self, other| {
			return vec2 { x = self.x + other.x, y = self.y + other.y }
		}
	}
	vec2 impl std.traits.Sub {
		dif = |self, other| {
			return vec2 { x = self.x - other.x, y = self.y - other.y }
		}
	}
	vec2 impl Crunch {
		crunch = |self, other| {
			return self.x - self.y + other
		}
		name = |self| {
			if self == 1 {
				return "vec2"
			} else {
				return "vec4"
			}
		}
	}
}

vec2 first = vec2 { x = 7, y = 11 }
vec2 second = vec2 { x = 11, y = 7 }

// not allowed
// vec2 sum = first + second

// allowed
use has_impls.vec2_add
vec2 sum = first + second

// allowed
use has_impls.*
vec2 diff = first - second 
int crunched = first.crunch(4)

trait SortAndSum = std.traits.Add + std.traits.Ord
// can also be inline: int(&list(&(std.traits.Add + std.traits.Ord)))
int(&list(&SortAndSum)) sort_and_sum = |nums| {
	(*nums).sort()
	return nums.sum()
}

// int already built-in impl on Add and Ord
list(int) im_so_fucking_tired = [3, 1, 4, 1, 5]

int unbeatable = im_so_fucking_tired.sort_and_sum()
