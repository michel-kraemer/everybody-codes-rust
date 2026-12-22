var A: "_.#?+o";
var L: "_.#?+o";
var R: "_.#?+o";
var T: "_.#?+o";
var B: "_.#?+o";

down B;
up T;
left L;
right R;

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
