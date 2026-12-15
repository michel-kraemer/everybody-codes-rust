var A: "ABC_";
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
    "_" => {
      break;
    }
  }

  clear A;
  right A;
}
