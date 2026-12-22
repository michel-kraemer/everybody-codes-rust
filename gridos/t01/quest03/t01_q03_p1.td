var A: "#";
var B: "";
var C: "";

right AB;
down BC;

loop {
  match A {
    "=" => {
      put A '~';
      right ABC;
      while A == "=" {
        put A '~';
        put B '~';
        right ABC;
      }
      clear C;
    }

    "_" => {
      break;
    }
  }

  right ABC;
}