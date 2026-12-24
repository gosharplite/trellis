Feature: The README says what is tested

  Rule: the README names the systems on which the gate passes

    Example: after this round
      Given the gate passes on macOS and on Linux
      When somebody reads how to use trellis
      Then the README names macOS and Linux as tested
      And it does not say that trellis is tested on Linux only
