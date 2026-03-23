defmodule ExSysinfo.CPU do
  use TypedStruct

  typedstruct do
    field(:id, integer())
    field(:count, integer())
    field(:usage, float())
  end
end
