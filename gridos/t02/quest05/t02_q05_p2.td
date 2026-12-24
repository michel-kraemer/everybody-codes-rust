var A: "";
var L: "";
var R: "";
var T: "";
var B: "";

var Z: "";
var V: "";
var W: "";
var X: "";
var Y: "";

# create two cursors
left L;
right R;
up T;
down B;

left V;
right W;
up X;
down Y;

# trace path of first cursor
loop {
  match LRTB {
    ".###" | "..##" | ".##." | ".#.#" => {
      put A '#';
      left ALRTB;
    }

    "#.##" | "#..#" | "#.#." => {
      put A '#';
      right ALRTB;
    }

    "##.#" | "##.." => {
      put A '#';
      up ALRTB;
    }

    "###." => {
      put A '#';
      down ALRTB;
    }

    "?###" | "?.##" | "?##." => {
      put L '+';
      break;
    }

    "#?##" | "#?#." => {
      put R '+';
      break;
    }

    "##?#" | "##?." => {
      put T '+';
      break;
    }

    "###?" => {
      put B '+';
      break;
    }
  }
}
put A '#';

# trace path of second cursor
loop {
  match VWXY {
    ".###" => {
      put Z '#';
      left ZVWXY;
    }

    "#.##" | "+.##" => {
      put Z '#';
      right ZVWXY;
    }

    "##.#"=> {
      put Z '#';
      up ZVWXY;
    }

    "###." | "#+#." | "+##." | "##+." => {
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
