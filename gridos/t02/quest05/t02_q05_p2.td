var A: "?+.";
var L: "#";
var R: "#";
var T: "#";
var B: "#";

var Z: "?+";
var V: "#+";
var W: "#+";
var X: "#+";
var Y: "#";

# create two cursors
down B;
up T;
left L;
right R;

left V;
right W;
up X;
down Y;

# simulate if-else
loop {
  if L == "." | "?" {
    put A '#';
    left ALRTB;
    break;
  }
  if R == "."  | "?" {
    put A '#';
    right ALRTB;
    break;
  }
  if T == "."  | "?" {
    put A '#';
    up ALRTB;
    break;
  }
  if B == "."  | "?" {
    put A '#';
    down ALRTB;
    break;
  }
}

# trace path of first cursor
match A {
  "?" => {
    put A '+';
  }
  "." => {
    put A '#';
    loop {
      match LRTB {
        ".###" => {
          put A '#';
          left ALRTB;
        }

        "#.##" => {
          put A '#';
          right ALRTB;
        }

        "##.#"=> {
          put A '#';
          up ALRTB;
        }

        "###." => {
          put A '#';
          down ALRTB;
        }

        "?###" => {
          put L '+';
          break;
        }

        "#?##" => {
          put R '+';
          break;
        }

        "##?#" => {
          put T '+';
          break;
        }

        "###?" => {
          put B '+';
          break;
        }
      }
    }
  }
}

loop {
  if V == "." | "?" {
    put Z '#';
    left ZVWXY;
    break;
  }
  if W == "."  | "?" {
    put Z '#';
    right ZVWXY;
    break;
  }
  if X == "."  | "?" {
    put Z '#';
    up ZVWXY;
    break;
  }
  if Y == "."  | "?" {
    put Z '#';
    down ZVWXY;
    break;
  }
}

# trace path of second cursor
loop {
  match VWXY {
    ".###" => {
      put Z '#';
      left ZVWXY;
    }

    "#.##" => {
      put Z '#';
      right ZVWXY;
    }

    "##.#"=> {
      put Z '#';
      up ZVWXY;
    }

    "###." => {
      put Z '#';
      down ZVWXY;
    }

    "?###" => {
      put V '+';
      break;
    }

    "#?##" => {
      put W '+';
      break;
    }

    "##?#" => {
      put X '+';
      break;
    }

    "###?" => {
      put Y '+';
      break;
    }
  }
}
