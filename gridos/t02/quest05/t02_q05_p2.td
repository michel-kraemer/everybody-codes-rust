var A: "_.#?+o";
var L: "_.#?+o";
var R: "_.#?+o";
var T: "_.#?+o";
var B: "_.#?+o";

var Z: "_.#?+o";
var V: "_.#?+o";
var W: "_.#?+o";
var X: "_.#?+o";
var Y: "_.#?+o";

down B;
up T;
left L;
right R;

left V;
right W;
up X;
down Y;

if L == "." | "?" {
  put A '#';
  left ALRTB;
}
if R == "."  | "?"{
  put A '#';
  right ALRTB;
}
if T == "."  | "?"{
  put A '#';
  up ALRTB;
}
if B == "."  | "?"{
  put A '#';
  down ALRTB;
}
if A == "." {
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
        left ALRTB;
        put A '+';
        break;
      }

      "#?##" => {
        right ALRTB;
        put A '+';
        break;
      }

      "##?#" => {
        up ALRTB;
        put A '+';
        break;
      }

      "###?" => {
        down ALRTB;
        put A '+';
        break;
      }
    }
  }
}
if A == "?" {
  put A '+';
}

if V == "." | "?" {
  put Z '#';
  left ZVWXY;
}
if W == "."  | "?"{
  put Z '#';
  right ZVWXY;
}
if X == "."  | "?"{
  put Z '#';
  up ZVWXY;
}
if Y == "."  | "?"{
  put Z '#';
  down ZVWXY;
}
if Z == "." {
  put Z '#';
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
        left ZVWXY;
        put Z '+';
        break;
      }

      "#?##" => {
        right ZVWXY;
        put Z '+';
        break;
      }

      "##?#" => {
        up ZVWXY;
        put Z '+';
        break;
      }

      "###?" => {
        down ZVWXY;
        put Z '+';
        break;
      }
    }
  }
}
if Z == "?" {
  put Z '+';
}
