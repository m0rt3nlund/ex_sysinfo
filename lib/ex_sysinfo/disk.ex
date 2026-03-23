defmodule ExSysinfo.Disk do
  use TypedStruct

  typedstruct do
    field(:id, integer())
    field(:name, String.t())
    field(:mount_point, String.t())
    field(:capacity, integer())
    field(:available, integer())
  end
end
