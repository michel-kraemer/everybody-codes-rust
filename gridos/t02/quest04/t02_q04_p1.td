var A: "V";
var B: "V_";

down B;

loop {
  # find fringe
  while B == "|" {
    down B;
  }

  # move A and B down until for as many steps as there are plain symbols
  down A;
  while A == "|" {
    down AB;
  }

  # clear fringe to the bottom
  while B == "V" {
    clear B;
    down B;
  }

  # move up until A reaches a blank character
  while A == "!" {
    up AB;
  }
  down A;

  # move to the right and check if we've reached the end of the chain
  right AB;
  if A == "_" {
    break;
  }

  # move B up too until it reaches the chain ('=' character)
  while B == "_" {
    up B;
  }

  # move to the right until the next decoration
  down B;
  while B == "_" {
    right AB;
  }
}
