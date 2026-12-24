Feature: The operator goes first, one turn at a time

  Rule: a waiting prompt goes ahead of waiting reports, and every report has its own turn

    Example: two jobs end and the operator types while a turn is running
      Given a turn is running
      And job 1 and then job 2 have ended meanwhile
      When the operator types the prompt "first look at this"
      Then the running turn is not disturbed
      And the screen says that 1 prompt and 2 reports are waiting
      When the running turn ends
      Then three turns run, one after another, for:
        | Order | Prompt               |
        | 1     | "first look at this" |
        | 2     | the report of job 1  |
        | 3     | the report of job 2  |

    Example: the operator types while a report is being handled
      Given the turn for the report of job 1 is running
      When the operator types the prompt "how is it going?"
      Then the turn for the report runs to its end
      And only then a turn runs for "how is it going?"
