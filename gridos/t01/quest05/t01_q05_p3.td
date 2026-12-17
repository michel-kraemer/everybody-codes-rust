var A: "";
var B: "";
var C: "";
var D: "";

right B;
down C;
down D;
right D;

put A '+';
right A;
right B;
right C;
right D;

# right
loop {
  match ABCD {
    "..@@" | "..@." | "..+@" => {
      put A '+';
      right A;
      right B;
      right C;
      right D;
    }

    "...@" => {
      put A '+';
      down A;
      down B;
      down C;
      down D;
    }

    ".@.." => {
      put A '+';
      put C '+';
      right A;
      right B;
      right C;
      right D;
    }

    "@@.." => {
      put C '+';
      right A;
      right B;
      right C;
      right D;
    }

    "@..." => {
      put C '+';
      put D '+';
      put B '+';
      up A;
      up B;
      up C;
      up D;
      right A;
      right B;
      right C;
      right D;
    }

    "._._" => {
      put A '+';
      down A;
      down B;
      down C;
      down D;
      left A;
      left B;
      left C;
      left D;
      break;
    }
  }
}

# down
loop {
  match ABCD {
    "@.@." | "@..." | "+.@." => {
      put B '+';
      down A;
      down B;
      down C;
      down D;
    }

    "..@." => {
      put B '+';
      left A;
      left B;
      left C;
      left D;
    }

    "...@" | "+..@" => {
      put A '+';
      put B '+';
      down A;
      down B;
      down C;
      down D;
    }

    ".@.@" => {
      put A '+';
      down A;
      down B;
      down C;
      down D;
    }

    ".@.." => {
      put A '+';
      put C '+';
      put D '+';
      right A;
      right B;
      right C;
      right D;
      down A;
      down B;
      down C;
      down D;
    }

    "..__" => {
      put B '+';
      up A;
      up B;
      up C;
      up D;
      left A;
      left B;
      left C;
      left D;
      break;
    }
  }
}

# left
loop {
  match ABCD {
    "@@.." | ".@.." | "@+.." => {
      put D '+';
      left A;
      left B;
      left C;
      left D;
    }

    "@..." => {
      put D '+';
      up A;
      up B;
      up C;
      up D;
    }

    "..@." | ".+@." => {
      put B '+';
      put D '+';
      left A;
      left B;
      left C;
      left D;
    }

    "..@@" => {
      put B '+';
      left A;
      left B;
      left C;
      left D;
    }

    "...@" => {
      put A '+';
      put B '+';
      put C '+';
      down A;
      down B;
      down C;
      down D;
      left A;
      left B;
      left C;
      left D;
    }

    "_._." => {
      put D '+';
      up A;
      up B;
      up C;
      up D;
      right A;
      right B;
      right C;
      right D;
      break;
    }
  }
}

# up
loop {
  match ABCD {
    "...@" | ".@.@" | ".@.+" => {
      put C '+';
      up A;
      up B;
      up C;
      up D;
    }

    ".@.." => {
      put C '+';
      right A;
      right B;
      right C;
      right D;
    }

    "@..." | "@..+" => {
      put C '+';
      put D '+';
      up A;
      up B;
      up C;
      up D;
    }

    "@.@." => {
      put D '+';
      up A;
      up B;
      up C;
      up D;
    }

    "..@." | ".+@." => {
      put A '+';
      put B '+';
      put D '+';
      left A;
      left B;
      left C;
      left D;
      up A;
      up B;
      up C;
      up D;
    }

    "++.@" => {
      put C '+';
      break;
    }
  }
}
