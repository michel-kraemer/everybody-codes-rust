var A: "_";
var D: "" @ D;

loop {
  put D '_';
  if A == "_" {
    put A '#';
    break;
  }
  put D '#';
  down A;
  up D;
}

while A == "!" {
  print A "@";
}
