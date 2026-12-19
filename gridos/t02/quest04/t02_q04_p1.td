var A: "=|V_";
var B: "=|V_";

down B;

loop {
  while B == "|" {
    down B;
  }
  while A == "=" | "|" {
    down AB;
  }
  up B;
  while B == "V" {
    clear B;
    down B;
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
