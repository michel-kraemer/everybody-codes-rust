var A: "V=";
var B: "V_";

var D: "=";  # counter for 'V's in the fringe
var E: "=_"; # counter for '_'s in the fringe

# place counters and create a border so we know where they start
up DE;
up DE;
up E;
print D "=";
print E "=";

down B;

loop {
  # find fringe
  while B == "|" {
    down B;
  }

  loop {
    # clear counters
    left D;
    left E;
    while D == "V" {
      clear D;
      left D;
    }
    while E == "V" {
      clear E;
      left E;
    }
    right D;
    right E;

    # extend fringe and count how many 'V's and '_'s we see
    down A;
    while A == "|" {
      match B {
        "V" => {
          print E "V";
        }
        "_" => {
          put B 'V';
          print D "V";
        }
      }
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

  # move E down temporarily to check if D is longer, i.e. if we counted more
  # '_' characters than 'V' characters.
  down E;
  if E == "V" {
    # There were more '_' characters. Remove the last multiple.
    up AB;
    while A == "|" {
      clear B;
      up AB;
    }

    # We've removed too much, i.e. we've removed all fringe left. Fix that.
    if B == "|" {
      down AB;
      while A == "|" {
        put B 'V';
        down AB;
      }
    }
  }
  up E;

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

# remove counters, including their border
left DE;
while E == "!" {
  clear D;
  clear E;
  left DE;
}
while D == "!" {
  clear D;
  left D;
}
