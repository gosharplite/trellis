Feature: Showing a turn

  Rule: a turn's progress appears while the turn runs

    Example: the agent looks into the shed
      Given a turn is running for the prompt "where is the rake?"
      When the agent reports the progress "looking into the shed"
      Then the screen shows "looking into the shed"
      And the turn is still running

  Rule: a failed turn is shown with its exit code

    Example: the provider is unknown
      Given the turn for "hello" will fail with exit code 3, saying "the provider is unknown"
      When the operator sends the prompt "hello"
      Then the screen shows "the turn failed (exit code 3)"

  Rule: the reason of a failed turn is shown

    Example: the provider is unknown
      Given the turn for "hello" will fail with exit code 3, saying "the provider is unknown"
      When the operator sends the prompt "hello"
      Then the screen shows "the provider is unknown"

  Rule: the conversation goes on after a failed turn

    Example: a second question
      Given a turn has failed in the open conversation
      When the operator sends the prompt "and now?"
      Then the reply to "and now?" appears after the prompt

  Rule: control sequences in a reply are not obeyed

    Example: a reply that tries to clear the screen
      Given the reply to "show it" will hold sequences that clear the screen and rename the window
      When the operator sends the prompt "show it"
      Then the screen shows "before the sequence"
      And the control sequences have had no effect

  Rule: a process left behind by a turn does not hold up the conversation

    Example: the agent forgot a helper
      Given the turn for "start the helper" will leave a process behind that keeps its output open
      When the operator sends the prompt "start the helper"
      Then the turn ends although the process is still there

  Rule: a reply is shown whole, also when the terminal does not read for a while

    Example: a terminal that reads nothing for two seconds
      Given the reply to "list everything" will have 600 lines
      When the operator sends the prompt "list everything" to a terminal that does not read for 2 seconds
      Then the screen shows all 600 lines of the reply, in their order

    Example: a terminal that reads slowly all the time
      Given the reply to "list everything" will have 600 lines
      When the operator sends the prompt "list everything" to a terminal that reads 6000 bytes a second
      Then the screen shows all 600 lines of the reply, in their order
