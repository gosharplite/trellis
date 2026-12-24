Feature: A long prompt arrives whole

  Rule: a prompt reaches the agent whole, however long it is up to the limit

    Example: a pasted log
      Given an open conversation
      When the operator pastes a text of 300000 characters and sends it
      Then one turn runs
      And the agent gets exactly the pasted text

    Example: a report of a job
      Given a job has ended
      When its report is delivered
      Then the agent gets the whole wake prompt

  Rule: a prompt that is too long is not sent and not lost

    Example: one character too many
      Given an open conversation
      When the operator pastes a text of 1048577 characters and sends it
      Then no turn runs
      And the screen says that the prompt is too long, with its size and the limit
      And the whole text is still on the input line
      When the operator deletes the last character and sends the line
      Then one turn runs
      And the agent gets exactly the remaining 1048576 characters
