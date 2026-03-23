defmodule ExSysinfo.Network do
  use TypedStruct

  typedstruct do
    field(:id, integer())
    field(:name, String.t())
    field(:mac, String.t())
    field(:addresses, list(String.t()))
  end
end
