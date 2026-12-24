Feature: Opening the conversation

  Rule: trellis opens the conversation on the workspace the operator has chosen

    Example: the workspace "garden"
      Given the operator has chosen the workspace "garden"
      When the operator starts trellis
      Then the screen shows "trellis · garden"
      And the screen shows "ready"

  Rule: no turn runs before the first prompt

    Example: a fresh start
      Given the operator has chosen the workspace "garden"
      When the operator starts trellis
      Then no further turn runs

  Rule: a start without a chosen workspace is refused

    Example: a shell without the workspace set-up
      Given no workspace is chosen
      When the operator starts trellis
      Then the command is refused with a line that names "TELL_ME_HOME"

  Rule: a start on a workspace that is not a folder is refused

    Example: the folder has been removed
      Given the chosen workspace is not a folder
      When the operator starts trellis
      Then the command is refused with a line that names "not a folder"

  Rule: a start without a terminal is refused

    Example: started from a script
      Given the operator has chosen the workspace "garden"
      When trellis is started without a terminal
      Then the command is refused with a line that names "needs a terminal"
