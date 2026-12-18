var A: "><#@_v^O" @ A;
var B: "><#@_v^O" @ B;
var C: "><#@_v^O" @ C;

var D: "><#@_v^O" @ B;

var E: "><#@_v^O" @ B;
var F: "><#@_v^O" @ B;

up A;
put A 'O';

up A;
up A;

loop {
  while C == "<" | ">" {
    left C;
  }
  right C;
  right C;

  loop {
    while C == "<" | ">" | "#"  | "v" | "^" {
      if BC == "><" {
        print A "@";
        match B {
          ">" => put B 'v',
          "<" => put B '^',
        }
        match C {
          ">" => put C 'v',
          "<" => put C '^',
        }
      }
      right BC;
    }

    left BC;
    while B == "<" | ">" | "#" | "v" | "^" {
      left BC;
    }
    right BC;
    right C;

    if C == "_" {
      break;
    }
  }

  up BC;

  while B == "_" {
    right B;
  }

  while C == "_" {
    left C;
  }

  if B == "O" {
    break;
  }
}

loop {
  while D == ">" | "<" | "v" | "^" {
    match D {
      "v" => {
        put D '>';
      }
      "^" => {
        put D '<';
      }
    }
    right D;
  }

  left D;
  while D == ">" | "<" {
    left D;
  }
  up D;
  while D == "_" {
    right D;
  }
  if D == "O" {
    break;
  }
}

up F;

loop {
  loop {
    while E == "<" | ">" | "#"  | "v" | "^" {
      if F == "@" {
        break;
      }
      if FE == "><" {
        print A "@";
        match E {
          ">" => put E 'v',
          "<" => put E '^',
        }
        match F {
          ">" => put F 'v',
          "<" => put F '^',
        }
      }
      right EF;
    }
    if F == "@" {
      break;
    }

    left EF;
    while E == "<" | ">" | "#" | "v" | "^" {
      left EF;
    }
    right EF;
    up F;
  }

  while E == "<" | ">" | "#" | "v" | "^" {
    left EF;
  }
  right EF;
  put E 'P';
  loop {
    if F == "P" {
      break;
    }
    down F;
  }
  up EF;
  while E == "_" {
    right EF;
  }

  if E == "O" {
    break;
  }
}
