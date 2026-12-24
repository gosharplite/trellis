Feature: Sending a prompt

  Rule: a typed prompt runs exactly one turn with exactly the typed text

    Scenario Outline: <kind>
      Given a conversation is open on the workspace "garden"
      When the operator sends the prompt "<prompt>"
      Then turns run for these prompts, in this order:
        | prompt   |
        | <prompt> |

      Examples:
        | kind                     | prompt                         |
        | a plain question         | which trees do we have?        |
        | text that starts as flag | --new is a word here           |
        | wide characters          | 池塘的水泵正常嗎？             |
        | shell characters         | what does $HOME && 'x' * mean? |

  Rule: the reply appears after its prompt

    Example: one question
      Given a conversation is open on the workspace "garden"
      When the operator sends the prompt "which trees do we have?"
      Then the reply to "which trees do we have?" appears after the prompt

  Rule: an empty line runs nothing

    Example: only the Enter key
      Given a conversation is open on the workspace "garden"
      When the operator sends an empty line
      Then no further turn runs

  Rule: a pasted text with several lines is one prompt

    Example: three lines
      Given a conversation is open on the workspace "garden"
      When the operator pastes these lines and sends them:
        | line              |
        | water the roses   |
        | feed the fish     |
        | close the gate    |
      Then one turn runs with exactly these lines:
        | line              |
        | water the roses   |
        | feed the fish     |
        | close the gate    |

  Rule: what the operator is typing stays on the input line when a reply appears

    Example: half a sentence
      Given a turn is running for the prompt "which trees do we have?"
      And the operator has typed "please also water" without sending it
      When the running turn ends
      Then the reply to "which trees do we have?" appears after the prompt
      And the input line still holds "please also water"

  Rule: a prompt typed around the arrival of a reply is sent whole

    Example: the second half after the reply
      Given a reply has appeared after the operator typed "please also water"
      When the operator adds " the roses" and sends the line
      Then turns run for these prompts, in this order:
        | prompt                      |
        | please also water the roses |
