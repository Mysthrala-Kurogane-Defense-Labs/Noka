defmodule Noka.ErrorsTest do
  use ExUnit.Case, async: true

  test "shared rejections" do
    for %{"input" => input, "code" => code} <- JSON.decode!(File.read!("../fixtures/errors.json")) do
      result = with {:ok, m} <- Noka.Wire.decode(input), do: Noka.reduce(%Noka{}, m)
      assert result == {:error, code}
    end
  end
end
