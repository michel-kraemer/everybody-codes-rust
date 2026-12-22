var A: "#~_";
var S: "~_";

up S;

loop {
  match A {
    "=" => {
      # found a pond - fill it with water while counting in a stack how much
      # water we've used
      while A == "=" {
        print A "~";
        print S "~";
      }

      loop {
        # rewind to beginning of stack
        left S;
        while S == "~" {
          left S;
        }
        right S;

        # remove two items from the stack
        print S "__";
        if S == "_" {
          break;
        }

        # rewind to beginning of pond
        left A;
        while A == "~" {
          left A;
        }
        right A;
        down A;
        right A;

        # copy items from stack to pond
        while S == "~" {
          print A "~";
          right S;
        }
      }

      # move to the surface
      while A == "_" {
        up A;
      }
      while A == "!" {
        up A;
      }
      down A;
    }

    "_" => {
      break;
    }
  }

  right A;
}
