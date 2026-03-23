defmodule ExSysinfo.System do
  use TypedStruct

  typedstruct do
    field(:id, integer())
    field(:hostname, String.t())
    field(:uptime, integer())
    field(:os, String.t())
    field(:os_version, String.t())
    field(:os_architechture, String.t())
  end
end
