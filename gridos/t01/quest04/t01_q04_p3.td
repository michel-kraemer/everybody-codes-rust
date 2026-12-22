var A: "=|_";
var B: "";
var E: "_1";

right A;
left E;

loop {
  match AE {
    "|1" => {
      # found second shortest nail
      # go to first row
      while B == "!" {
        up AB;
      }
      down AB;
      break;
    }

    "|_" => {
      # found first shortest nail
      put E '1';

      # go to first row and next column
      while B == "!" {
        up AB;
      }
      right A;
    }
  }

  down AB;

  if B == "_" {
    # go to first row and next column
    up AB;
    while B == "!" {
      up AB;
    }
    right A;
  }
}

clear E;

while B == "!" {
  if A == "=" {
    # print nail head
    print A "|";

    # clear everything after it
    while A == "!" {
      print A "_";
    }

    # return to nail head
    while A == "_" {
      left A;
    }
  }

  down AB;
}
