var A: "><#@_" @ A;
var B: "><#@_" @ B;
var C: "><#@_" @ C;

up A;
put A 'O';

up A;

loop {
  while C == "<" | ">" {
    left C;
  }
  right C;
  right C;

  loop {
    while C == "<" | ">" | "#" {
      if BC == "><" {
        print A "@";
        # while C == "<" | ">" | "#"{
        #   right C;
        # }
        # while B == "<" | ">" | "#"{
        #   left B;
        # }
        # break;
        put B '#';
        put C '#';
      }
      right BC;
    }

    left BC;
    while B == "<" | ">" | "#"{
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
