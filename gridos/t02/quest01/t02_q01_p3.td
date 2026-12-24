var A: "_";
var B: "_";
var C: "" @ B;
var D: "" @ D;
var V: "_" @ A;
var W: "_" @ B;
var X: "_" @ C;
var Y: "_" @ D;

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

while V == "!" {
  # right down diagonal
  put V '@';
  right V;
  down V;

  # left down diagonal
  put W '@';
  left W;
  down W;

  # left up diagonal
  put X '@';
  left X;
  up X;

  # right up diagonal
  put Y '@';
  right Y;
  up Y;
}
