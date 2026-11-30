-- Patch: Door
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 2
    if n1 and not self._n1 then
        -- Turn thing over time [2]
        gabe.turn_over(self, "#1" --[[Door]], 90, 0.8)
        -- Play sound [4]
        gabe.sound("door", 1)
    elseif self._n1 and not n1 then
        -- Turn thing over time [3]
        gabe.turn_over(self, "#1" --[[Door]], -90, 0.8)
    end
    self._n1 = n1
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 gets_near 0 0
@2 turn_thing_over 250 0
@3 turn_thing_over 250 145
@4 play_sound 250 290
]]