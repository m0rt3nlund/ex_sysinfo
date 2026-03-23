defmodule ExSysinfo.Motherboard do
  use TypedStruct

  typedstruct do
    field(:id, integer())
    field(:name, String.t())
    field(:serial, String.t())
    field(:vendor_name, String.t())
    field(:version, String.t())
    field(:tag, String.t())
  end
end
