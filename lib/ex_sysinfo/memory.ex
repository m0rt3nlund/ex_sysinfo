defmodule ExSysinfo.Memory do
  use TypedStruct

  typedstruct do
    field(:total, integer())
    field(:available, integer())
    field(:free, integer())
  end
end
