defmodule PhxSchola.Repo do
  use Ecto.Repo,
    otp_app: :phx_schola,
    adapter: Ecto.Adapters.Postgres
end
