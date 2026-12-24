var A: "";
var L: "";
var R: "";
var T: "";
var B: "";

left L;
right R;
up T;
down B;

# trace path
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
