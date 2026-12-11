defmodule PhxSchola.Repo.Migrations.CreateStudents do
  use Ecto.Migration

  def change do
    create table(:students) do
      add :first_name, :string
      add :last_name, :string
      add :birthdate, :date
      add :info, :text

      timestamps(type: :utc_datetime)
    end
  end
end
