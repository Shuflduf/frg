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
		return self.len + other
	}
	name = |self| {
		return self + " the fucker"
	}
}

void(Smash) shitter = |shit| {
	shit.crunch(4)
	Smash.crunch(&shit, 4)
}
shitter(7)
shitter("seven")

str impl std.traits.Ord {
	compare = |self, other| {
		if self.len > other.len {
			return std.traits.OrdResult.Greater
		} else if other.len > self.len {
			return std.traits.OrdResult.Less
		} else {
			return std.traits.OrdResult.Equal
		}
	}
}

bool is_longer = "hiiiiiiii" > "byee"

type vec2 = struct { int x, int y }

mod has_impls = mod {
	vec2 impl std.traits.Add {
		sum = |self, other| {
			return vec2 { x = self.x + other.x, y = self.y + other.y }
		}
	}
	vec2 impl std.traits.Sub {
		dif = |self, other| {
			return vec2 { x = self.x - other.x, y = self.y - other.y }
		}
	}
}

vec2 first = vec2 { x = 7, y = 11 }
vec2 second = vec2 { x = 11, y = 7 }

// not allowed
// vec2 sum = first + second 

// allowed
use has_impls.*
vec2 sum = first + second 

trait SortAndSum = std.traits.Add + std.traits.Ord
// can also be inline: int(&list(&(std.traits.Add + std.traits.Ord)))
int(&list(&SortAndSum)) sort_and_sum = |nums| {
	(*nums).sort()
	return nums.sum()
}

list(int) im_so_fucking_tired = [3, 1, 4, 1, 5]

int sum = im_so_fucking_tired.sort_and_sum()
