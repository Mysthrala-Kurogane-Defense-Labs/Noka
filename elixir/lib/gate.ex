defmodule Noka.Gate do
  @moduledoc "Consume before dispatch inside a single session owner. Grants and confirmation are host data."
  @scope ~w(principal tenant session view object permission action)
  def consume(
        used,
        %{scope: scope, sensitive: sensitive, validate: check},
        %{"scope" => scope, "id" => id, "rev" => rev, "input" => input} = event,
        current,
        confirmed
      )
      when is_map(scope) and is_binary(id) and is_binary(input) and byte_size(input) <= 1024 and
             is_integer(rev) and map_size(event) == 4 and is_boolean(confirmed) and
             is_boolean(sensitive) and is_function(check, 1) do
    authorize(used, event, current, sensitive, confirmed, check)
  end

  def consume(_, _, _, _, _), do: {:error, "E_DENIED"}

  defp authorize(
         used,
         %{"scope" => scope, "id" => id, "input" => input} = event,
         current,
         sensitive,
         confirmed,
         check
       ) do
    allowed =
      String.valid?(input) and Enum.all?(@scope, &(is_binary(scope[&1]) and scope[&1] != ""))

    cond do
      not allowed or not Regex.match?(~r/\A[a-z][a-z0-9_]{0,63}\z/, id) -> {:error, "E_DENIED"}
      (sensitive and not confirmed) or check.(input) !== true -> {:error, "E_DENIED"}
      true -> reserve(used, event, current)
    end
  end

  defp reserve(used, %{"id" => id, "rev" => rev} = event, current) do
    cond do
      used[id] === event ->
        {:retry, used}

      Map.has_key?(used, id) ->
        {:error, "E_DENIED"}

      not is_integer(current) or current not in 1..9_007_199_254_740_991 or rev !== current ->
        {:error, "E_REV"}

      map_size(used) >= 8192 ->
        {:error, "E_LIMIT"}

      true ->
        {:dispatch, Map.put(used, id, event)}
    end
  end
end
