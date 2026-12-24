Feature: Talking with the agent on one screen

  Rule: every typed prompt gets one turn, and its reply appears in the conversation

    Example: a first conversation, with a turn that fails in the middle
      Given the operator has chosen the workspace "garden"
      When the operator starts trellis
      Then the conversation screen opens on "garden"
      And no turn has run
      When the operator types the prompt "which trees do we have?"
      Then the agent's progress appears while the turn runs
      And the reply appears after the prompt
      And exactly one turn ran, with the prompt "which trees do we have?"
      When the operator types a prompt whose turn fails
      Then the screen says that the turn failed, and why
      When the operator types the prompt "and which flowers?"
      Then the reply appears after the prompt

  Rule: what the operator is typing stays whole

    Example: a reply arrives in the middle of a sentence
      Given a turn is running
      And the operator has typed "please also water" without sending it
      When the reply appears
      Then the input line still holds "please also water"
      When the operator goes on with " the roses" and sends it
      Then a turn runs with the prompt "please also water the roses"

    Example: a pasted text with several lines is one prompt
      Given an open conversation
      When the operator pastes a text of three lines and sends it
      Then exactly one turn runs, with all three lines

  Rule: trellis starts only where a conversation is possible

    Example: no workspace has been chosen
      Given the operator has not chosen a workspace
      When the operator starts trellis
      Then trellis refuses and says in one line that no workspace is chosen
