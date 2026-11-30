-- Patch: Plank 25
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function on_snap(self, other, pull)
    -- Joint snaps [1]
    self.snapped_from = other
    -- Show text on screen [2]
    gabe.show_text("The bridge gave way!", 4, "middle", self.id)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 joint_snaps 0 0
@2 show_text 260 0
]]