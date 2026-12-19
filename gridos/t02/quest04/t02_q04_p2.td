var A: "=|V_";
var B: "=|V_";

down B;
loop {
  while B == "|" {
    down B;
  }

  loop {
    down A;
    while A == "|" {
      put B 'V';
      down AB;
    }

    if B == "_" {
      break;
    }

    up A;
    while A == "|" {
      up A;
    }
  }

  while A == "_" | "V" | "|" {
    up A;
  }
  while B == "_" | "V" | "|" {
    up B;
  }
  right AB;
  down B;

  while B == "_" {
    if A == "_" {
      break;
    }
    right AB;
  }
  if A == "_" {
    break;
  }
}
