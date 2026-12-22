var A: "_.#?+o";
var L: "_.#?+o";
var R: "_.#?+o";
var T: "_.#?+o";
var B: "_.#?+o";

var E: "_.#?+o";


down B;
up T;
left L;
right R;

put A 'o';

while A == "!" {
  up ALRBTE;
}
down ALRBTE;

while A == "!" {
  left ALRBTE;
}
right ALRBTE;

up E;
up E;

loop {
  clear E;

  loop {
    while A == "!" {
      if A == "o" {
        if L == "." {
          put L 'o';
          put E 'o';
        }
        if R == "." {
          put R 'o';
          put E 'o';
        }
        if T == "." {
          put T 'o';
          put E 'o';
        }
        if B == "." {
          put B 'o';
          put E 'o';
        }

        if L == "?" {
          put L '+';
          put E 'o';
        }
        if R == "?" {
          put R '+';
          put E 'o';
        }
        if T == "?" {
          put T '+';
          put E 'o';
        }
        if B == "?" {
          put B '+';
          put E 'o';
        }
      }
      right ALRBT;
    }
    left ALRBT;

    down ALRBT;
    if A == "_" {
      break;
    }

    while A == "!" {
      if A == "o" {
        if L == "." {
          put L 'o';
          put E 'o';
        }
        if R == "." {
          put R 'o';
          put E 'o';
        }
        if T == "." {
          put T 'o';
          put E 'o';
        }
        if B == "." {
          put B 'o';
          put E 'o';
        }

        if L == "?" {
          put L '+';
          put E 'o';
        }
        if R == "?" {
          put R '+';
          put E 'o';
        }
        if T == "?" {
          put T '+';
          put E 'o';
        }
        if B == "?" {
          put B '+';
          put E 'o';
        }
      }
      left ALRBT;
    }
    right ALRBT;

    down ALRBT;
    if A == "_" {
      break;
    }
  }

  up ALRBT;

  if E == "_" {
    break;
  }

  clear E;

  loop {
    while A == "!" {
      if A == "o" {
        if L == "." {
          put L 'o';
          put E 'o';
        }
        if R == "." {
          put R 'o';
          put E 'o';
        }
        if T == "." {
          put T 'o';
          put E 'o';
        }
        if B == "." {
          put B 'o';
          put E 'o';
        }

        if L == "?" {
          put L '+';
          put E 'o';
        }
        if R == "?" {
          put R '+';
          put E 'o';
        }
        if T == "?" {
          put T '+';
          put E 'o';
        }
        if B == "?" {
          put B '+';
          put E 'o';
        }
      }
      right ALRBT;
    }
    left ALRBT;

    while A == "!" {
      left ALRBT;
    }
    right ALRBT;
    up ALRBT;
    if A == "_" {
      break;
    }
  }

  down ALRBT;

  if E == "_" {
    break;
  }
}


