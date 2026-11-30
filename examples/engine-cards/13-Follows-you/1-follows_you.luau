-- Patch: Follows you
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- If [2]
    local distance_to_4: number = gabe.distance(self, "#2" --[[Player]])
    local less_than_3: boolean = (2 < distance_to_4)
    if less_than_3 then
        -- Walk to [5]
        gabe.walk_to(self, "#2" --[[Player]], 1.5)
    else
        -- Stop walking [6]
        self.move = nil
    end
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 0
@2 if 250 0
@3 less 0 110
@4 distance -250 110
@5 walk_to 500 0
@6 stop_walking 500 123
]]