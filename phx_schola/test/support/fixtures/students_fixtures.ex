defmodule PhxSchola.StudentsFixtures do
  @moduledoc """
  This module defines test helpers for creating
  entities via the `PhxSchola.Students` context.
  """

  @doc """
  Generate a student.
  """
  def student_fixture(attrs \\ %{}) do
    {:ok, student} =
      attrs
      |> Enum.into(%{
        birthdate: ~D[2026-12-10],
        first_name: "some first_name",
        info: "some info",
        last_name: "some last_name"
      })
      |> PhxSchola.Students.create_student()

    student
  end
end
