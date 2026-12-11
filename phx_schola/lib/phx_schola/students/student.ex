defmodule PhxSchola.Students.Student do
  use Ecto.Schema
  import Ecto.Changeset

  schema "students" do
    field :first_name, :string
    field :last_name, :string
    field :birthdate, :date
    field :info, :string

    timestamps(type: :utc_datetime)
  end

  @doc false
  def changeset(student, attrs) do
    student
    |> cast(attrs, [:first_name, :last_name, :birthdate, :info])
    |> validate_required([:first_name, :last_name, :birthdate, :info])
  end
end
