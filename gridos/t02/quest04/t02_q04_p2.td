var A: "V=";
var B: "V_";

down B;

loop {
  # find fringe
  while B == "|" {
    down B;
  }

  loop {
    # put as many 'V's at B as there are '|'s at A
    down A;
    while A == "|" {
      put B 'V';
      down AB;
    }

    if B == "_" {
      # we've reached the end of the fringe
      break;
    }

    # there is more fringe, move A back up and repeat
    up A;
    while A == "|" {
      up A;
    }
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
