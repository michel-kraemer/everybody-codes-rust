var A: "";
var B: "";
var C: "" @ D;

put A '+';

right ABC;
down B;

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
