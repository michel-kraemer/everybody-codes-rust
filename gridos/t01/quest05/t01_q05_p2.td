var A: "";
var B: "";
var C: "";

put A '+';

right ABC;
down BC;
down C;

# right
loop {
  # above
  loop {
    match ABC {
      "!@!" => {
        put A '+';
        right ABC;
      }
      "!.!" => {
        break;
      }
    }
  }

  # gap
  put A '+';
  put B '+';
  put C '+';
  right ABC;

  if A == "_" {
    break;
  }

  # below
  loop {
    match ABC {
      "!@!" => {
        put C '+';
        right ABC;
      }
      "!.!" => {
        break;
      }
    }
  }

  # gap
  put A '+';
  put B '+';
  put C '+';
  right ABC;

  # it's not necessary to check if A is '_' because the number of gaps is
  # always even
}

# turn 90°
left ABC;
down A;
left BC;
left C;
down AB;

# down
loop {
  # right
  loop {
    match ABC {
      "!@!" => {
        put A '+';
        down ABC;
      }
      "!.!" => {
        break;
      }
    }
  }

  # gap
  put A '+';
  put B '+';
  put C '+';
  down ABC;

  if A == "_" {
    break;
  }

  # left
  loop {
    match ABC {
      "!@!" => {
        put C '+';
        down ABC;
      }
      "!.!" => {
        break;
      }
    }
  }

  # gap
  put A '+';
  put B '+';
  put C '+';
  down ABC;
}
