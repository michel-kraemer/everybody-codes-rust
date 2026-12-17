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
    }

    ".___" => {
      put A '+';
      break;
    }
  }
}