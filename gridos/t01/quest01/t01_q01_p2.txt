var A: "ABCD_";
var W: "";

up W;

loop {
  match A {
    "B" => {
      print A "P";
      continue;
    }
    "C" => {
      print A "P";
      print W "PP";
      continue;
    }
    "D" => {
      print A "P";
      print W "PPPP";
      continue;
    }
    "_" => {
      break;
    }
  }

  clear A;
  right A;
}
