defmodule PhxSchola.StudentsTest do
  use PhxSchola.DataCase

  alias PhxSchola.Students

  describe "students" do
    alias PhxSchola.Students.Student

    import PhxSchola.StudentsFixtures

    @invalid_attrs %{info: nil, first_name: nil, last_name: nil, birthdate: nil}

    test "list_students/0 returns all students" do
      student = student_fixture()
      assert Students.list_students() == [student]
    end

    test "get_student!/1 returns the student with given id" do
      student = student_fixture()
      assert Students.get_student!(student.id) == student
    end

    test "create_student/1 with valid data creates a student" do
      valid_attrs = %{
        info: "some info",
        first_name: "some first_name",
        last_name: "some last_name",
        birthdate: ~D[2026-12-10]
      }

      assert {:ok, %Student{} = student} = Students.create_student(valid_attrs)
      assert student.info == "some info"
      assert student.first_name == "some first_name"
      assert student.last_name == "some last_name"
      assert student.birthdate == ~D[2026-12-10]
    end

    test "create_student/1 stores long info (20k+ characters)" do
      info = String.duplicate("a", 25_000)

      assert {:ok, %Student{} = student} =
               Students.create_student(%{
                 first_name: "Ada",
                 last_name: "Lovelace",
                 birthdate: ~D[2010-12-10],
                 info: info
               })

      assert Students.get_student!(student.id).info == info
    end

    test "create_student/1 with invalid data returns error changeset" do
      assert {:error, %Ecto.Changeset{}} = Students.create_student(@invalid_attrs)
    end

    test "update_student/2 with valid data updates the student" do
      student = student_fixture()

      update_attrs = %{
        info: "some updated info",
        first_name: "some updated first_name",
        last_name: "some updated last_name",
        birthdate: ~D[2026-12-11]
      }

      assert {:ok, %Student{} = student} = Students.update_student(student, update_attrs)
      assert student.info == "some updated info"
      assert student.first_name == "some updated first_name"
      assert student.last_name == "some updated last_name"
      assert student.birthdate == ~D[2026-12-11]
    end

    test "update_student/2 with invalid data returns error changeset" do
      student = student_fixture()
      assert {:error, %Ecto.Changeset{}} = Students.update_student(student, @invalid_attrs)
      assert student == Students.get_student!(student.id)
    end

    test "delete_student/1 deletes the student" do
      student = student_fixture()
      assert {:ok, %Student{}} = Students.delete_student(student)
      assert_raise Ecto.NoResultsError, fn -> Students.get_student!(student.id) end
    end

    test "change_student/1 returns a student changeset" do
      student = student_fixture()
      assert %Ecto.Changeset{} = Students.change_student(student)
    end
  end
end
