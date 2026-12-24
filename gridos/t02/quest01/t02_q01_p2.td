var A: "_";
var B: "_";
var C: "" @ B;
var D: "" @ D;

# look for vertical middle
loop {
  put D '_';
  if A == "_" {
    print A "@";
    break;
  }
  put D '#';
  down A;
  up D;
}

# horizontal ribbon
while A == "!" {
  print A "@";
}

# look for horizontal middle
loop {
  put C '_';
  if B == "_" {
    put B '@';
    down B;
    break;
  }
  put C '#';
  right B;
  left C;
}

# vertical ribbon
while B == "!" {
  put B '@';
  down B;
}
