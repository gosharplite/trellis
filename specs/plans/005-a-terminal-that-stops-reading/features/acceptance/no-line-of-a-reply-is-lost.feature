Feature: No line of a reply is lost

  Rule: a reply is on the screen whole, also when the terminal did not read for a while

    Example: the terminal is busy for two seconds
      Given an open conversation
      And the agent will reply with 600 lines
      When the operator sends a prompt
      And the terminal reads nothing for 2 seconds
      Then all 600 lines of the reply are on the screen, in their order
      And the turn has ended after them

    Example: the terminal reads slowly all the time
      Given an open conversation
      And the agent will reply with 600 lines
      When the operator sends a prompt
      And the terminal reads so slowly that the reply takes longer than the limit for what a turn left behind
      Then all 600 lines of the reply are on the screen, in their order
      And the turn has ended after them

  Rule: what a turn left behind does not keep it open

    Example: a process that goes on writing
      Given a turn has ended and left a process behind that writes without end
      When the terminal reads as usual
      Then the turn still ends
