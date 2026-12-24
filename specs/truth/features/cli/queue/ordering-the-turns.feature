Feature: Ordering the turns

  Rule: a prompt goes ahead of reports that came first, and each report has a turn of its own

    Example: two reports and then a prompt
      Given a turn is running for the prompt "look after the garden"
      And these are waiting, in the order they came:
        | waiting            |
        | report of job 1    |
        | report of job 2    |
        | first look at this |
      When the running turn ends
      Then turns run for these prompts, in this order:
        | prompt             |
        | first look at this |
        | report of job 1    |
        | report of job 2    |

  Rule: prompts run in the order they were typed

    Example: two prompts
      Given a turn is running for the prompt "look after the garden"
      And these are waiting, in the order they came:
        | waiting |
        | first   |
        | second  |
      When the running turn ends
      Then turns run for these prompts, in this order:
        | prompt |
        | first  |
        | second |

  Rule: a prompt does not interrupt the turn of another prompt

    Example: a second thought
      Given a turn is running for the prompt "look after the garden"
      When the operator sends the prompt "first look at this"
      Then the turn is still running
      And no further turn runs

  Rule: a prompt does not interrupt the turn of a report

    Example: the agent is reading a report
      Given a turn is running for the report of job 1
      When the operator sends the prompt "how is it going?"
      Then the turn is still running
      And no further turn runs

  Rule: a job that ends does not interrupt a turn

    Example: a report arrives
      Given a turn is running while job 1 is running
      When job 1 ends with exit code 0
      Then the turn is still running
      And no further turn runs

  Rule: the screen says what is waiting

    Example: two reports and a prompt
      Given a turn is running for the prompt "look after the garden"
      And these are waiting, in the order they came:
        | waiting         |
        | report of job 1 |
        | report of job 2 |
      When the operator sends the prompt "first look at this"
      Then the screen shows "turn running · 1 prompt and 2 reports waiting"
